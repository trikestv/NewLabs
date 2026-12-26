import { desktop, loadDirs } from './folders.tsx'; import { createRoot } from 'react-dom/client'; import './fonts.css'; import './style.css'; import { App } from './App.tsx'; import { init } from './store.ts';
if (desktop()) document.documentElement.classList.add('tb');
void init().finally(() => { createRoot(document.getElementById('root')!).render(<App />); void loadDirs(); });
