const { spawnSync } = require('node:child_process');

const bundle = process.platform === 'win32' ? 'nsis' : 'app';
const result = spawnSync(process.execPath, [
    require.resolve('@litevar/vitul/bin/vitul.js'),
    'build', '--bundles', bundle, '--ci', '--', '--locked',
], {
    env: { ...process.env, TAURI_APP_PATH: 'src-vitul' },
    stdio: 'inherit',
});

if (result.error) throw result.error;
process.exitCode = result.status ?? 1;
