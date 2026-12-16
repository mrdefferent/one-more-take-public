const {app, BrowserWindow, Menu, screen, session} = require('electron');
const {join} = require('node:path');
const {pathToFileURL} = require('node:url');

const startPage = pathToFileURL(join(__dirname, 'game.html')).href;
let window;
function createWindow() {
  const area = screen.getPrimaryDisplay().workAreaSize;
  const width = Math.min(1440, Math.floor(area.width * .94), Math.floor((area.height - 64)*16/9));
  window = new BrowserWindow({
    width, height: Math.round(width*9/16), useContentSize: true,
    minWidth: 800, minHeight: 500, show: false, autoHideMenuBar: true,
    title: 'Ещё один дубль', backgroundColor: '#100e0e',
    webPreferences: { nodeIntegration: false, contextIsolation: true, sandbox: true, webSecurity: true, autoplayPolicy: 'no-user-gesture-required' }
  });
  const contents=window.webContents;
  contents.setWindowOpenHandler(()=>({action:'deny'}));
  contents.on('will-navigate', event=>event.preventDefault());
  window.once('ready-to-show', ()=>window.show());
  window.on('closed', ()=>{window=null});
  window.loadURL(startPage);
}
app.whenReady().then(()=>{
  Menu.setApplicationMenu(null);
  const storage = session.defaultSession;
  storage.webRequest.onBeforeRequest({urls:['http://*/*','https://*/*','ws://*/*','wss://*/*']},
    (_details, done)=>done({cancel:true}));
  const allowed = (contents,permission) => contents===window?.webContents &&
    (permission==='pointerLock'||permission==='fullscreen');
  storage.setPermissionRequestHandler((contents,permission,done)=>done(allowed(contents,permission)));
  storage.setPermissionCheckHandler(allowed);
  createWindow();
});
app.on('window-all-closed', ()=>app.quit());
