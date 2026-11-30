// Must come first: installs the browser IPC mock (no-op inside the real app).
import './browser-mock'
import { installBrowserMock } from './browser-mock'
installBrowserMock()

import React from 'react'
import ReactDOM from 'react-dom/client'
import App from './App'
import './index.css'

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
)