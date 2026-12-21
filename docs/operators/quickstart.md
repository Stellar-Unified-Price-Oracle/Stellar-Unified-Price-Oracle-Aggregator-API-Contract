# Operator Quickstart: From Key Generation to First Accepted Submission

This guide walks a new price oracle operator through the full path on **testnet** using
[`stellar-cli`](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli):
create an identity, get whitelisted, post a bond (if bonds are enabled), submit a price,
and verify the submission on the explorer.

The whole flow takes about **10–15 minutes** on a fresh machine.

> **Prerequisites**
> - `stellar-cli` installed (`stellar --version` should print a version).
> - `curl` and `jq` for the verification steps.
> - A funded testnet account (the commands below create and fund one for you).
> - The oracle contract ID and the admin account (provided by the maintainers, or
>   the values you deployed locally — see [Local network](#local-network-ci)).

Set a few shell variables once so the commands below can be copy-pasted verbatim:

```bash
export NETWORK=testnet
export ORACLE_ID=<ORACLE_CONTRACT_ID>      # e.g. C... (from the deployment)
export ADMIN_IDENTITY=oracle-admin         # identity that controls the whitelist
export OPERATOR_IDENTITY=operator          # the identity you are creating
```

---

## 1. Create and fund your operator identity

```bash
stellar keys generate "$OPERATOR_IDENTITY" --network "$NETWORK" --fund
stellar keys address "$OPERATOR_IDENTITY"
```

`--fund` uses Friendbot on testnet to fund the new account with test XLM. Copy the
printed public key (`G...`) — this is the address the admin will whitelist.

If you already have a key you want to use, import it instead:

```bash
stellar keys add "$OPERATOR_IDENTITY" --secret-key
```

---

## 2. Get whitelisted

Only whitelisted sources may submit prices. Ask the admin to add your address, or,
if you control the admin identity, run:

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$ADMIN_IDENTITY" \
  --network "$NETWORK" \
  -- add_source \
  --source "$(stellar keys address "$OPERATOR_IDENTITY")"
```

Confirm you are whitelisted:

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- is_source \
  --source "$(stellar keys address "$OPERATOR_IDENTITY")"
```

The command prints `true`. If it prints `false`, the whitelist transaction has not
been applied yet — re-run step 2 or check with the admin.

> The same commands are wrapped in `scripts/oracle-cli.sh` (`add-source`, `is-source`),
> which you can use instead of the raw `stellar contract invoke` calls.

---

## 3. Post a bond (only if bonds are enabled)

Some deployments require operators to post a bond before submitting. Check whether a
bond is required:

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- bond_amount
```

If the returned amount is `0`, bonds are disabled — skip to step 4.

Otherwise, post the bond (the amount is in the token's smallest unit; the bond token
is the one configured on the contract):

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- post_bond \
  --operator "$(stellar keys address "$OPERATOR_IDENTITY")" \
  --amount <BOND_AMOUNT>
```

Verify the bond is recorded:

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- bond_of \
  --operator "$(stellar keys address "$OPERATOR_IDENTITY")"
```

---

## 4. Submit your first price

Submit a price for a supported asset pair. The asset is identified by its contract
address (or the pair symbol the deployment uses — check `supported_assets`):

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- submit \
  --source "$(stellar keys address "$OPERATOR_IDENTITY")" \
  --asset <ASSET_ADDRESS> \
  --price <PRICE> \
  --timestamp "$(date +%s)"
```

- `<PRICE>` is an integer in the contract's price scale (see the contract's
  `decimals`/`price_scale` setting).
- `--timestamp` must be within the contract's accepted freshness window; using the
  current Unix time is the safe default.

A successful submission returns the transaction hash and exits `0`. If the call fails,
the most common causes are:

| Error | Cause | Fix |
| --- | --- | --- |
| `not whitelisted` | Step 2 not applied | Re-run step 2 |
| `bond required` | Bonds enabled, no bond posted | Run step 3 |
| `stale timestamp` | Timestamp outside window | Use `$(date +%s)` |
| `unsupported asset` | Asset not configured | Check `supported_assets` |

---

## 5. Verify on the explorer

Look up the transaction on the Stellar testnet explorer:

```bash
TX_HASH=<TRANSACTION_HASH_FROM_STEP_4>
echo "https://stellar.expert/explorer/testnet/tx/$TX_HASH"
```

Open the URL and confirm the transaction succeeded and invoked the oracle contract.

You can also read back the stored price directly from the contract:

```bash
stellar contract invoke \
  --id "$ORACLE_ID" \
  --source "$OPERATOR_IDENTITY" \
  --network "$NETWORK" \
  -- get_price \
  --asset <ASSET_ADDRESS>
```

The returned price should match what you submitted in step 4.

---

## Local network (CI)

The same commands work against a local network. The CI job
`.github/workflows/operator-quickstart.yml` starts a local network, deploys the
contract, and runs every command in this guide end-to-end, failing on the first error.

To reproduce locally:

```bash
# Start a local network and capture its config
stellar network start local

# Deploy the oracle contract (see scripts/ for the deploy helper)
export NETWORK=local
export ORACLE_ID=<DEPLOYED_CONTRACT_ID>
export ADMIN_IDENTITY=oracle-admin
export OPERATOR_IDENTITY=operator

# Then run steps 1–5 above with NETWORK=local.
```

On a local network, `--fund` uses the local Friendbot; if it is unavailable, fund the
account manually with `stellar keys fund "$OPERATOR_IDENTITY" --network local`.

---

## Quick reference

| Step | Command |
| --- | --- |
| Create identity | `stellar keys generate operator --network testnet --fund` |
| Whitelist | `stellar contract invoke --id $ORACLE_ID --source oracle-admin --network testnet -- add_source --source <G...>` |
| Check whitelist | `stellar contract invoke --id $ORACLE_ID --source operator --network testnet -- is_source --source <G...>` |
| Post bond | `stellar contract invoke --id $ORACLE_ID --source operator --network testnet -- post_bond --operator <G...> --amount <N>` |
| Submit price | `stellar contract invoke --id $ORACLE_ID --source operator --network testnet -- submit --source <G...> --asset <A...> --price <P> --timestamp $(date +%s)` |
| Verify | `https://stellar.expert/explorer/testnet/tx/<TX_HASH>` |