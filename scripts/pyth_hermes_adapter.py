#!/usr/bin/env python3
"""Fetch Pyth Hermes prices and submit attestations to the oracle contract."""

import argparse
import json
import sys
import tomllib
import urllib.parse
import urllib.request
import subprocess


def load_feeds(path):
    with open(path, "rb") as handle:
        config = tomllib.load(handle)
    defaults = config.get("defaults", {})
    feeds = config.get("feeds", [])
    if not feeds:
        raise ValueError("config contains no [[feeds]] entries")
    return defaults, feeds


def fetch_feed(base_url, feed_id):
    query = urllib.parse.urlencode({"ids[]": feed_id, "parsed": "true"})
    url = f"{base_url.rstrip('/')}/v2/updates/price/latest?{query}"
    with urllib.request.urlopen(url, timeout=15) as response:
        payload = json.load(response)
    for feed in payload.get("parsed", []):
        if feed.get("id", "").lower() == feed_id.lower():
            return feed.get("price")
    raise RuntimeError(f"feed {feed_id} missing from Hermes response")


def submit(contract_id, source, network, asset, price_feed):
    attestation = {
        "feed_id": price_feed["id"] if "id" in price_feed else price_feed["_id"],
        "price": str(price_feed["price"]),
        "conf": str(price_feed["conf"]),
        "expo": str(price_feed["expo"]),
        "publish_time": str(price_feed["publish_time"]),
    }
    command = [
        "stellar", "contract", "invoke",
        "--id", contract_id,
        "--source", source,
        "--network", network,
        "--", "pyth_submit_price",
        "--source", source,
        "--asset", asset,
        "--attestation", json.dumps(attestation),
    ]
    subprocess.run(command, check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--config", default="config/pyth-feeds.toml")
    parser.add_argument("--contract-id", required=True)
    parser.add_argument("--source", required=True)
    parser.add_argument("--network", required=True)
    args = parser.parse_args()

    defaults, feeds = load_feeds(args.config)
    for feed in feeds:
        asset = feed["asset"]
        feed_id = feed["feed_id"].lower()
        price = fetch_feed(defaults.get("hermes_url", "https://hermes.pyth.network"), feed_id)
        price["_id"] = feed_id
        submit(args.contract_id, args.source, args.network, asset, price)


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"pyth adapter error: {exc}", file=sys.stderr)
        raise
