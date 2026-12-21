// Custom deployments own their complete kernel inventory.
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

if (!process.env.STKCRAFT_WEB_KERNELS_JSON) {
  const python = process.env.STKCRAFT_WEB_PYTHON || (process.platform === 'win32' ? 'python' : 'python3');
  const script = fileURLToPath(new URL('../tools/bootstrap_web_fov.py', import.meta.url));
  execFileSync(python, [script], { stdio: 'inherit' });
}
