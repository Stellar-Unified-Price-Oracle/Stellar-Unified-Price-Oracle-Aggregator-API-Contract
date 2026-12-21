const ERROR_CODES = {
  0: 'NotAuthorized',
  1: 'AlreadyInitialized',
  2: 'AssetNotRegistered',
  3: 'AssetAlreadyRegistered',
  4: 'SourceAlreadyExists',
  5: 'SourceNotFound',
  6: 'InsufficientSources',
  7: 'InvalidPrice',
  8: 'NoData',
  9: 'InvalidTimestamp',
  10: 'InvalidConfiguration',
  11: 'DescriptionTooLong',
  12: 'ContractPaused',
  13: 'TimelockNotReady',
  14: 'OperationNotFound',
  15: 'PriceBelowMinimum',
  16: 'RateLimitExceeded',
  17: 'InvalidDuration',
  18: 'SubscriptionExpired',
  19: 'MigrationInProgress',
  20: 'NoMigrationInProgress',
  21: 'SourceNameEmpty',
  22: 'SourceNameTooLong',
  23: 'MaxSourcesReached',
  24: 'InvalidOperationType',
  25: 'Reentrant',
  26: 'SourceNotPendingRemoval',
  27: 'CooldownNotElapsed',
  28: 'MaxAssetsReached',
  29: 'ReasonTooLong',
  30: 'RecordsLimitExceeded',
  31: 'CommitHashMismatch',
  32: 'CommitExpired',
  33: 'CommitNotFound',
  34: 'RevealWindowClosed',
  35: 'AlreadyCommitted',
  36: 'InvalidCommitRound',
  37: 'CommitRevealRequired',
  40: 'AlreadyFinalized',
  41: 'PriceRetracted',
  42: 'FinalityPending',
  43: 'InsufficientFinality',
  44: 'ReorgDetected',
  50: 'RelayerNotAuthorized',
  51: 'RelayerAlreadyExists',
  52: 'ReputationTooHighToSlash',
  53: 'MaxSubscriptionsReached',
  57: 'ProposalNotFound',
  58: 'AlreadyApproved',
  59: 'ProposalAlreadyExecuted',
  60: 'InsufficientBond',
  61: 'StakeTokenNotConfigured',
  62: 'SourceSuspended',
  63: 'InvalidDemeritThreshold',
  64: 'InvalidGovernanceConfig',
  65: 'PriceOutOfBounds',
  66: 'AssetPaused',
  67: 'CircuitBreakerTripped',
  75: 'OperationLimitExceeded',
  76: 'ArithmeticOverflow',
  77: 'PoolAlreadyExists',
  78: 'PoolNotFound',
  79: 'SlippageExceeded',
  80: 'AmmPriceManipulation',
  81: 'OutOfSubmissionWindow',
  82: 'ChannelNotFound',
  83: 'ChannelAlreadyOpen',
  84: 'ExoticCycleLimitExceeded',
  85: 'ExoticCycleDetected',
  86: 'ExoticAssetNotConfigured',
  87: 'FeeMarketBelowMinimum',
  88: 'ApprovalNotFound',
  89: 'MsNotQueueHead',
  90: 'MsQuorumNotReached',
  91: 'BondTooSmall',
  92: 'ProposalAlreadyDisputed',
  93: 'ProposalAlreadyResolved',
  94: 'ProposalExpired',
  95: 'ProposalNotDisputed',
  96: 'ZkProofInvalid',
  97: 'ZkVkNotSet',
  98: 'ZkInvalidPublicSignals',
  99: 'SignatureExpired',
  100: 'InvalidNonce',
  101: 'SigningKeyNotRegistered',
  102: 'NotificationConfigInvalid',
  103: 'ExportLimitExceeded',
  104: 'ExportNotFound',
  110: 'InvalidPriority',
  111: 'PriorityTimelockNotReady',
  112: 'InvalidProof',
  113: 'ProofTypeMismatch',
  114: 'TooManyCallbacks',
  115: 'CallbackNotFound',
  116: 'InvalidAssetSelection',
  118: 'PriceNotFrozen',
  119: 'RelayerBondInsufficient',
  120: 'RelayerFailureThresholdNotReached',
  121: 'BatchEmpty',
  122: 'BatchTooLarge',
  123: 'BatchNotFeePrioritized',
};

const METHOD_METADATA = {
  get_price: { kind: 'view', label: 'get_price', args: [
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
    { name: 'max_age', type: 'u64', placeholder: '600' },
  ]},
  get_source_price: { kind: 'view', label: 'get_source_price', args: [
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
    { name: 'source', type: 'address', placeholder: 'G...' },
  ]},
  get_all_prices: { kind: 'view', label: 'get_all_prices', args: [
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
  ]},
  is_source: { kind: 'view', label: 'is_source', args: [
    { name: 'source', type: 'address', placeholder: 'G...' },
  ]},
  is_asset_registered: { kind: 'view', label: 'is_asset_registered', args: [
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
  ]},
  submit_price: { kind: 'invoke', label: 'submit_price', args: [
    { name: 'source', type: 'address', placeholder: 'G...' },
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
    { name: 'price', type: 'i128', placeholder: '1000000' },
    { name: 'timestamp', type: 'u64', placeholder: '1710000000' },
    { name: 'nonce', type: 'u64', placeholder: '1' },
  ]},
  register_asset: { kind: 'invoke', label: 'register_asset', args: [
    { name: 'asset', type: 'address', placeholder: 'CDS...' },
  ]},
  add_source: { kind: 'invoke', label: 'add_source', args: [
    { name: 'source', type: 'address', placeholder: 'G...' },
    { name: 'name', type: 'string', placeholder: 'BTC Feed' },
  ]},
  delegate_relayer: { kind: 'invoke', label: 'delegate_relayer', args: [
    { name: 'source', type: 'address', placeholder: 'G...' },
    { name: 'relayer', type: 'address', placeholder: 'G...' },
    { name: 'nonce', type: 'u64', placeholder: '1' },
    { name: 'expiration_ledger', type: 'u32', placeholder: '200000' },
    { name: 'signature', type: 'bytes', placeholder: 'hex' },
  ]},
};

const dom = {
  rpcUrl: document.getElementById('rpcUrl'),
  contractId: document.getElementById('contractId'),
  networkPassphrase: document.getElementById('networkPassphrase'),
  methodSelect: document.getElementById('methodSelect'),
  modeSelect: document.getElementById('modeSelect'),
  argsContainer: document.getElementById('argsContainer'),
  writeFields: document.getElementById('writeFields'),
  signerSecret: document.getElementById('signerSecret'),
  responseOutput: document.getElementById('responseOutput'),
  errorCodeInput: document.getElementById('errorCodeInput'),
  errorLookupOutput: document.getElementById('errorLookupOutput'),
  callBtn: document.getElementById('callBtn'),
  resetBtn: document.getElementById('resetBtn'),
  errorLookupBtn: document.getElementById('errorLookupBtn'),
  feedAsset: document.getElementById('feedAsset'),
  loadFeedBtn: document.getElementById('loadFeedBtn'),
  feedOutput: document.getElementById('feedOutput'),
};

const explorerConfig = window.ORACLE_EXPLORER_CONFIG || {};
dom.rpcUrl.value = explorerConfig.rpcUrl || dom.rpcUrl.value;
dom.contractId.value = explorerConfig.contractId || dom.contractId.value;

function populateMethods() {
  const options = Object.entries(METHOD_METADATA)
    .map(([key, value]) => `<option value="${key}">${value.label}</option>`)
    .join('');
  dom.methodSelect.innerHTML = options;
  renderArgs();
}

function renderArgs() {
  const method = dom.methodSelect.value;
  const metadata = METHOD_METADATA[method];
  const mode = dom.modeSelect.value;
  dom.writeFields.classList.toggle('hidden', mode === 'view' || !metadata || metadata.kind !== 'invoke');

  dom.argsContainer.innerHTML = (metadata.args || [])
    .map((arg) => `
      <label>
        ${arg.name}
        <input data-arg="${arg.name}" type="text" placeholder="${arg.placeholder || ''}" />
      </label>
    `)
    .join('');
}

function getArgValues() {
  const method = dom.methodSelect.value;
  const fields = [...document.querySelectorAll('[data-arg]')];
  const metadata = METHOD_METADATA[method];
  const values = {};
  for (const arg of metadata.args) {
    const input = fields.find((field) => field.dataset.arg === arg.name);
    values[arg.name] = input ? input.value.trim() : '';
  }
  return values;
}

function parseValue(raw, type) {
  if (raw === '' || raw === null || raw === undefined) {
    return undefined;
  }
  switch (type) {
    case 'address':
      return StellarSdk.Address.fromString(raw);
    case 'string':
      return raw;
    case 'u64':
    case 'u32':
      return Number(raw);
    case 'i128':
      return BigInt(raw);
    case 'bytes':
      return raw.startsWith('0x') ? raw.slice(2) : raw;
    default:
      return raw;
  }
}

function serializeForDisplay(value) {
  if (typeof value === 'bigint') return value.toString();
  if (Array.isArray(value)) return value.map(serializeForDisplay);
  if (value && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value).map(([k, v]) => [k, serializeForDisplay(v)])
    );
  }
  return value;
}

function formatJson(value) {
  return JSON.stringify(serializeForDisplay(value), null, 2);
}

async function simulateView(server, contract, method, args = []) {
  const tx = new StellarSdk.TransactionBuilder(new StellarSdk.Account('GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF', '0'), {
    fee: '100',
    networkPassphrase: dom.networkPassphrase.value.trim() || StellarSdk.Networks.TESTNET,
  })
    .addOperation(contract.call(method, ...args.map((arg) => StellarSdk.nativeToScVal(arg))))
    .setTimeout(30)
    .build();

  const sim = await server.simulateTransaction(tx);
  if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
    throw new Error(sim.error || 'Simulation error');
  }
  return sim.result?.retval ? StellarSdk.scValToNative(sim.result.retval) : undefined;
}

async function loadLiveFeed() {
  const contractId = dom.contractId.value.trim();
  const assetAddress = dom.feedAsset.value.trim();
  if (!contractId || !assetAddress) {
    dom.feedOutput.textContent = 'Set a contract ID and asset address first.';
    return;
  }

  dom.feedOutput.textContent = 'Loading live feed...';
  try {
    const asset = StellarSdk.Address.fromString(assetAddress);
    const server = new StellarSdk.SorobanRpc.Server(
      dom.rpcUrl.value.trim() || 'https://soroban-testnet.stellar.org',
      { allowHttp: true },
    );
    const contract = new StellarSdk.Contract(contractId);
    const [aggregate, sourcePrices, contractPaused, assetPaused] = await Promise.all([
      simulateView(server, contract, 'get_price', [asset, 300]),
      simulateView(server, contract, 'get_all_prices', [asset]),
      simulateView(server, contract, 'is_paused'),
      simulateView(server, contract, 'is_asset_paused', [asset]),
    ]);
    const timestamp = aggregate ? Number(aggregate.timestamp) : null;
    const ageSeconds = timestamp === null ? null : Math.max(0, Math.floor(Date.now() / 1000 - timestamp));
    const sources = (sourcePrices || []).map((entry) => ({
      source: String(entry.source),
      price: String(entry.price),
      timestamp: Number(entry.timestamp),
      age_seconds: Math.max(0, Math.floor(Date.now() / 1000 - Number(entry.timestamp))),
    }));

    dom.feedOutput.textContent = formatJson({
      asset: assetAddress,
      aggregate: aggregate ? {
        price: String(aggregate.price),
        timestamp,
        age_seconds: ageSeconds,
        freshness: ageSeconds <= 300 ? 'fresh' : 'stale',
        source_count: Number(aggregate.num_sources),
      } : null,
      contributing_sources: sources,
      paused: { contract: Boolean(contractPaused), asset: Boolean(assetPaused) },
    });
  } catch (error) {
    dom.feedOutput.textContent = formatJson({
      error: error instanceof Error ? error.message : String(error),
    });
  }
}

function errorLookup(code) {
  const parsed = Number(code);
  if (!Number.isInteger(parsed)) {
    dom.errorLookupOutput.textContent = 'Enter a valid integer error code.';
    return;
  }
  const label = ERROR_CODES[parsed] || 'UnknownErrorCode';
  dom.errorLookupOutput.textContent = `Code ${parsed}: ${label}`;
}

async function callContract() {
  const rpcUrl = dom.rpcUrl.value.trim() || 'https://soroban-testnet.stellar.org';
  const contractId = dom.contractId.value.trim();
  const method = dom.methodSelect.value;
  const mode = dom.modeSelect.value;

  if (!contractId) {
    dom.responseOutput.textContent = 'Set a valid contract ID before calling the network.';
    return;
  }

  try {
    const server = new StellarSdk.SorobanRpc.Server(rpcUrl, { allowHttp: true });
    const contract = new StellarSdk.Contract(contractId);
    const methodMeta = METHOD_METADATA[method];
    const args = methodMeta.args.map((arg) => parseValue(getArgValues()[arg.name], arg.type));
    const filteredArgs = args.filter((arg) => arg !== undefined);

    if (mode === 'view') {
      const tx = new StellarSdk.TransactionBuilder(new StellarSdk.Account('GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF', '0'), {
        fee: '100',
        networkPassphrase: dom.networkPassphrase.value.trim() || StellarSdk.Networks.TESTNET,
      })
        .addOperation(contract.call(method, ...filteredArgs.map((arg) => StellarSdk.nativeToScVal(arg))))
        .setTimeout(30)
        .build();

      const sim = await server.simulateTransaction(tx);
      if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
        throw new Error(sim.error || 'Simulation error');
      }

      const raw = sim.result?.retval;
      const response = raw ? StellarSdk.scValToNative(raw) : undefined;
      dom.responseOutput.textContent = formatJson(response);
      return;
    }

    const signerSecret = dom.signerSecret.value.trim();
    if (!signerSecret) {
      dom.responseOutput.textContent = 'A signer secret is required for invoke calls.';
      return;
    }

    const signer = StellarSdk.Keypair.fromSecret(signerSecret);
    const account = await server.getAccount(signer.publicKey());
    const tx = new StellarSdk.TransactionBuilder(account, {
      fee: '100000',
      networkPassphrase: dom.networkPassphrase.value.trim() || StellarSdk.Networks.TESTNET,
    })
      .addOperation(contract.call(method, ...filteredArgs.map((arg) => StellarSdk.nativeToScVal(arg))))
      .setTimeout(30)
      .build();

    const prepared = await server.prepareTransaction(tx);
    prepared.sign(signer);
    const sendResult = await server.sendTransaction(prepared);

    let status = sendResult.status;
    let hash = sendResult.hash;
    let result;

    for (let i = 0; i < 10 && status === 'PENDING'; i++) {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      const txResult = await server.getTransaction(hash);
      status = txResult.status;
      if (status === 'SUCCESS') {
        result = txResult.returnValue ? StellarSdk.scValToNative(txResult.returnValue) : null;
        break;
      }
      if (status === 'FAILED') {
        throw new Error(JSON.stringify(txResult, null, 2));
      }
    }

    if (status !== 'SUCCESS') {
      throw new Error(`Transaction status: ${status}`);
    }

    dom.responseOutput.textContent = formatJson(result ?? { status, hash });
  } catch (error) {
    dom.responseOutput.textContent = formatJson({
      error: error instanceof Error ? error.message : String(error),
      request: {
        rpcUrl,
        contractId,
        method,
        mode,
      },
    });
  }
}

dom.methodSelect.addEventListener('change', renderArgs);
dom.modeSelect.addEventListener('change', renderArgs);
dom.errorLookupBtn.addEventListener('click', () => errorLookup(dom.errorCodeInput.value));
dom.callBtn.addEventListener('click', callContract);
dom.loadFeedBtn.addEventListener('click', loadLiveFeed);
dom.resetBtn.addEventListener('click', () => {
  dom.responseOutput.textContent = '{}';
  dom.errorLookupOutput.textContent = 'Enter an error code';
  dom.signerSecret.value = '';
  dom.contractId.value = '';
  dom.methodSelect.value = 'get_price';
  dom.modeSelect.value = 'view';
  renderArgs();
});

populateMethods();
renderArgs();
errorLookup(50);

// --- #1019: Asset price chart with source breakdown ---
const CHART_COLORS = [
  '#5ad7a3', // aggregate (emerald)
  '#61a8ff', // source 1
  '#f2a65a', // source 2
  '#c792ea', // source 3
  '#ff6d7a', // source 4
  '#7fd1b9', // source 5
  '#ffd166', // source 6
];

const chartDom = {
  asset: document.getElementById('chartAsset'),
  indexerUrl: document.getElementById('indexerUrl'),
  loadBtn: document.getElementById('loadChartBtn'),
  status: document.getElementById('chartStatus'),
  svg: document.getElementById('priceChart'),
  legend: document.getElementById('chartLegend'),
  breakdown: document.getElementById('sourceBreakdown'),
};

function shortAddr(addr) {
  const s = String(addr || '');
  return s.length > 14 ? `${s.slice(0, 6)}…${s.slice(-4)}` : s;
}

function renderPriceChart(seriesList) {
  const svg = chartDom.svg;
  const legend = chartDom.legend;
  const breakdown = chartDom.breakdown;
  if (!svg || !legend || !breakdown) return;

  svg.innerHTML = '';
  legend.innerHTML = '';
  breakdown.innerHTML = '';

  const allPoints = seriesList.flatMap((s) => s.points);
  if (allPoints.length === 0) {
    return;
  }

  const width = 860;
  const height = 280;
  const pad = { top: 20, right: 24, bottom: 38, left: 74 };
  const plotW = width - pad.left - pad.right;
  const plotH = height - pad.top - pad.bottom;

  const xs = allPoints.map((p) => p.timestamp);
  const ys = allPoints.map((p) => p.price);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  const spanX = maxX - minX || 1;
  const spanY = maxY - minY || Math.max(Math.abs(minY) * 0.01, 1);

  const scaleX = (x) => pad.left + ((x - minX) / spanX) * plotW;
  const scaleY = (y) => pad.top + plotH - ((y - minY) / spanY) * plotH;

  const svgEl = (tag, attrs = {}, text = null) => {
    const el = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [k, v] of Object.entries(attrs)) {
      el.setAttribute(k, String(v));
    }
    if (text !== null) el.textContent = text;
    return el;
  };

  // Horizontal grid lines + Y-axis labels
  for (let i = 0; i <= 4; i++) {
    const frac = i / 4;
    const val = minY + frac * spanY;
    const y = scaleY(val);
    svg.appendChild(svgEl('line', {
      x1: pad.left, y1: y, x2: width - pad.right, y2: y,
      stroke: 'rgba(151,173,204,0.16)', 'stroke-dasharray': '4 4',
    }));
    svg.appendChild(svgEl('text', {
      x: pad.left - 8, y: y + 4, 'text-anchor': 'end',
      fill: '#98a9c8', 'font-size': '11',
    }, val.toFixed(4)));
  }

  // X-axis endpoints
  svg.appendChild(svgEl('text', {
    x: pad.left, y: height - 10, fill: '#98a9c8', 'font-size': '11',
  }, new Date(minX * 1000).toISOString().slice(11, 19)));
  svg.appendChild(svgEl('text', {
    x: width - pad.right, y: height - 10, 'text-anchor': 'end',
    fill: '#98a9c8', 'font-size': '11',
  }, new Date(maxX * 1000).toISOString().slice(11, 19)));

  // Plot each series
  seriesList.forEach((series, idx) => {
    const color = CHART_COLORS[idx % CHART_COLORS.length];
    const sorted = [...series.points].sort((a, b) => a.timestamp - b.timestamp);
    if (sorted.length >= 2) {
      const d = sorted
        .map((p, i) => `${i === 0 ? 'M' : 'L'}${scaleX(p.timestamp).toFixed(2)},${scaleY(p.price).toFixed(2)}`)
        .join(' ');
      svg.appendChild(svgEl('path', {
        d,
        fill: 'none',
        stroke: color,
        'stroke-width': series.isAggregate ? '2.8' : '1.6',
        'stroke-dasharray': series.isAggregate ? '' : '5 3',
        opacity: series.isAggregate ? '1' : '0.88',
      }));
    }
    sorted.forEach((p) => {
      const dot = svgEl('circle', {
        cx: scaleX(p.timestamp).toFixed(2),
        cy: scaleY(p.price).toFixed(2),
        r: series.isAggregate ? '4' : '3',
        fill: color,
      });
      const title = svgEl('title', {}, `${series.label}: ${p.price} @ ${new Date(p.timestamp * 1000).toISOString()}`);
      dot.appendChild(title);
      svg.appendChild(dot);
    });

    const item = document.createElement('span');
    item.className = 'legend-item';
    const swatch = document.createElement('span');
    swatch.className = 'legend-swatch';
    swatch.style.background = color;
    item.appendChild(swatch);
    item.appendChild(document.createTextNode(series.label));
    legend.appendChild(item);
  });

  // Source breakdown table (latest point per series)
  const table = document.createElement('table');
  table.className = 'breakdown-table';
  table.innerHTML = '<thead><tr><th>Series</th><th>Latest Price</th><th>Timestamp</th><th>Samples</th></tr></thead><tbody></tbody>';
  const tbody = table.querySelector('tbody');
  seriesList.forEach((s) => {
    const latest = [...s.points].sort((a, b) => b.timestamp - a.timestamp)[0];
    const tr = document.createElement('tr');
    tr.innerHTML = `<td>${s.label}</td><td>${latest.price}</td><td>${new Date(latest.timestamp * 1000).toISOString()}</td><td>${s.points.length}</td>`;
    tbody.appendChild(tr);
  });
  breakdown.appendChild(table);
}

async function loadAssetPriceChart() {
  const asset = chartDom.asset?.value.trim();
  if (!asset) {
    if (chartDom.status) chartDom.status.textContent = 'Enter an asset address first.';
    return;
  }
  const indexerBase = chartDom.indexerUrl?.value.trim().replace(/\/+$/, '');
  if (chartDom.status) chartDom.status.textContent = 'Loading price history…';

  // 1. Prefer indexer API if provided
  if (indexerBase) {
    try {
      const resp = await fetch(`${indexerBase}/assets/${encodeURIComponent(asset)}/history`);
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const data = await resp.json();
      const series = [];
      if (Array.isArray(data.aggregate) && data.aggregate.length) {
        series.push({
          label: 'Aggregate (median)',
          isAggregate: true,
          points: data.aggregate.map((p) => ({
            timestamp: Number(p.timestamp),
            price: Number(p.price),
          })),
        });
      }
      if (data.sources && typeof data.sources === 'object') {
        for (const [src, pts] of Object.entries(data.sources)) {
          if (Array.isArray(pts) && pts.length) {
            series.push({
              label: `Source ${shortAddr(src)}`,
              isAggregate: false,
              points: pts.map((p) => ({
                timestamp: Number(p.timestamp),
                price: Number(p.price),
              })),
            });
          }
        }
      }
      if (series.length) {
        renderPriceChart(series);
        if (chartDom.status) {
          chartDom.status.textContent = `Loaded ${series.length} series from indexer API for ${shortAddr(asset)}.`;
        }
        return;
      }
    } catch (err) {
      if (chartDom.status) {
        chartDom.status.textContent = `Indexer unavailable (${err.message}); falling back to live RPC snapshot.`;
      }
    }
  }

  // 2. Fallback: live RPC snapshot via get_price + get_all_prices
  const rpcUrl = dom.rpcUrl.value.trim();
  const contractId = dom.contractId.value.trim();
  if (!contractId) {
    if (chartDom.status) {
      chartDom.status.textContent = 'Provide an Indexer API URL or a Contract ID for live RPC fallback.';
    }
    return;
  }
  try {
    const server = new StellarSdk.SorobanRpc.Server(rpcUrl, { allowHttp: rpcUrl.startsWith('http://') });
    const contract = new StellarSdk.Contract(contractId);
    const assetScVal = StellarSdk.Address.fromString(asset).toScVal();
    const dummySource = StellarSdk.Keypair.random();
    const account = new StellarSdk.Account(dummySource.publicKey(), '0');
    const networkPassphrase = dom.networkPassphrase.value.trim();

    const sim = async (method, args) => {
      const tx = new StellarSdk.TransactionBuilder(account, {
        fee: StellarSdk.BASE_FEE,
        networkPassphrase,
      })
        .addOperation(contract.call(method, ...args))
        .setTimeout(30)
        .build();
      const res = await server.simulateTransaction(tx);
      if (StellarSdk.SorobanRpc.Api.isSimulationError(res)) {
        throw new Error(res.error);
      }
      return res.result?.retval ? StellarSdk.scValToNative(res.result.retval) : null;
    };

    const [agg, entries] = await Promise.all([
      sim('get_price', [assetScVal, StellarSdk.nativeToScVal(0, { type: 'u64' })]),
      sim('get_all_prices', [assetScVal]),
    ]);

    const series = [];
    if (agg) {
      series.push({
        label: 'Aggregate (median)',
        isAggregate: true,
        points: [{ timestamp: Number(agg.timestamp), price: Number(agg.price) }],
      });
    }
    if (Array.isArray(entries)) {
      const bySource = new Map();
      for (const e of entries) {
        const key = String(e.source);
        if (!bySource.has(key)) bySource.set(key, []);
        bySource.get(key).push({ timestamp: Number(e.timestamp), price: Number(e.price) });
      }
      for (const [src, pts] of bySource.entries()) {
        series.push({ label: `Source ${shortAddr(src)}`, isAggregate: false, points: pts });
      }
    }

    if (!series.length) {
      if (chartDom.status) chartDom.status.textContent = `No price data found for ${shortAddr(asset)}.`;
      return;
    }
    renderPriceChart(series);
    if (chartDom.status) {
      chartDom.status.textContent = `Rendered live RPC snapshot (${series.length} series) for ${shortAddr(asset)}.`;
    }
  } catch (err) {
    if (chartDom.status) {
      chartDom.status.textContent = `Failed to load chart: ${err instanceof Error ? err.message : String(err)}`;
    }
  }
}

if (chartDom.loadBtn) {
  chartDom.loadBtn.addEventListener('click', loadAssetPriceChart);
}
