// Installe Pesidée, l'utilise, le ferme, le rouvre, puis le désinstalle. Usage : node essais/windows.cjs
const { execFileSync, spawn } = require('child_process'), fs = require('fs'), path = require('path'), assert = require('assert');
const { chromium } = require('playwright-core');
const R = path.join(__dirname, 'resultats'); fs.mkdirSync(R, { recursive: true });
const attendre = (ms) => new Promise((r) => setTimeout(r, ms)), dit = (t) => console.log('✓ ' + t);
const jusqua = async (f, quoi, s = 40) => { for (let i = 0; i < s * 2; i++) { try { const x = await f(); if (x) return x; } catch {} await attendre(500); } throw new Error('Attendu en vain : ' + quoi); };
const ps = (c) => execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' });
const photo = (n) => ps(`Add-Type -A System.Windows.Forms,System.Drawing; $b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); $i.Save('${path.join(R, n)}')`);
const reponses = path.join(process.env.APPDATA, 'io.github.mailtomehome-stack.pesidee', 'reponses.json');
let p, nav;
const lancer = async (exe) => {
  p = spawn(exe, { stdio: 'ignore' });
  let fin = null; p.once('exit', (c) => { fin = c; });
  nav = await jusqua(() => chromium.connectOverCDP('http://127.0.0.1:9333', { timeout: 5000 }), 'la fenêtre', 25).catch((e) => {
    console.log('Code de sortie :', fin, ps(`Get-Process Pesidee,msedgewebview2 -EA 0 | Format-Table Name,Id,MainWindowTitle | Out-String; Get-CimInstance Win32_Process -Filter "name='msedgewebview2.exe'" | select -First 1 -Expand CommandLine; netstat -ano | Select-String 9333; Get-WinEvent -MaxEvents 5 -EA 0 -FilterHashtable @{LogName='Application';Level=2} | Format-List TimeCreated,Message | Out-String`));
    throw e; });
  const page = await jusqua(() => nav.contexts()[0].pages()[0], 'la page');
  await page.waitForSelector('#nav a'); return page;
};
const fermer = async () => { await nav.close(); const fini = new Promise((r) => p.once('exit', r)); ps(`(Get-Process -Id ${p.pid}).CloseMainWindow()`); await Promise.race([fini, attendre(8000).then(() => { throw new Error('La fenêtre ne se ferme pas'); })]); };
(async () => {
  // Port de pilotage, ouvert par une règle de cette machine d'essai et non par le logiciel.
  ps("$k='HKLM:\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments'; New-Item $k -Force | Out-Null; Set-ItemProperty $k 'Pesidee.exe' '--remote-debugging-port=9333'");
  // Sur la machine Windows 11 d'essai, l'écran d'accueil du système (confidentialité) recouvre tout et capte le clavier.
  console.log(ps("Get-Process *OOBE*,*CloudExperience*,WWAHost,StartMenuExperienceHost,SearchHost -EA 0 | % { $_.Name; Stop-Process $_ -Force -EA 0 }; exit 0"));
  execFileSync(path.join(__dirname, '..', 'sortie', 'Pesidee-windows.exe'), ['/S']);
  const lieu = path.join(process.env.LOCALAPPDATA, 'Pesidée'), exe = path.join(lieu, 'Pesidee.exe');
  assert(fs.existsSync(exe), 'exécutable absent : ' + exe); dit('installé dans ' + lieu);
  const liens = ps("Get-ChildItem $env:APPDATA\\Microsoft\\Windows\\'Start Menu',$env:USERPROFILE\\Desktop -Recurse -Filter Pesid*.lnk | % FullName"); console.log(liens); assert(liens.trim(), 'aucun raccourci');
  let page = await lancer(exe);
  const erreurs = []; page.on('pageerror', (e) => erreurs.push(e.message)); page.on('console', (m) => m.type() === 'error' && erreurs.push(m.text()));
  dit('ouvert, page ' + page.url()); await attendre(1500); photo('1-ouverture.png');
  await page.locator('[data-x="8"],[data-q="8"]').first().fill('12');
  await jusqua(() => JSON.parse(fs.readFileSync(reponses, 'utf8')).r['8'] === '12', 'la réponse dans le fichier'); dit('réponse écrite dans ' + reponses);
  await page.click('a[href="#journal"]'); await page.fill('#jtxt', 'Décision d’essai : é à ç €'); await page.click('[data-act=noter]');
  await attendre(500); photo('2-journal.png');
  // Vraie boîte de dialogue Windows.
  const f = path.join(R, 'sauvegarde.json');
  ps(`(New-Object -Com WScript.Shell).AppActivate(${p.pid}) | Out-Null`); await page.click('[data-bureau=sauver]'); await attendre(5000); photo('3-enregistrer.png');
  // Par l'automatisation de l'interface, comme un lecteur d'écran : sans dépendre de la fenêtre qui a le clavier.
  ps(`Add-Type -A UIAutomationClient,UIAutomationTypes; $A=[Windows.Automation.AutomationElement]; $T=[Windows.Automation.TreeScope]::Descendants
    function C($p,$v) { New-Object Windows.Automation.PropertyCondition($p,$v) }
    $f=$A::RootElement.FindFirst('Children',(C $A::ProcessIdProperty ${p.pid})); $d=$A::RootElement.FindAll('Children',(C $A::ProcessIdProperty ${p.pid})) + $f.FindAll($T,(C $A::ClassNameProperty '#32770')) | ? { $_.Current.ClassName -eq '#32770' } | select -First 1
    $n=$d.FindAll($T,(C $A::AutomationIdProperty '1001')) | ? { $_.Current.ClassName -eq 'Edit' } | select -First 1
    $n.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue('${f}')
    $d.FindFirst('Children',(C $A::AutomationIdProperty '1')).GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()`);
  await jusqua(() => JSON.parse(fs.readFileSync(f, 'utf8')).j[0].txt === 'Décision d’essai : é à ç €', 'le fichier de sauvegarde', 15); dit('sauvegarde enregistrée par la boîte de dialogue');
  const refus = await page.evaluate(() => window.__TAURI__.core.invoke('lien', { adresse: 'file:///C:/Windows' }).then(() => 'accepté', (e) => e)); assert.equal(refus, 'Lien refusé.');
  await page.evaluate(() => { location.href = 'https://example.com/'; }).catch(() => {}); await attendre(1500);
  assert(/tauri\.localhost/.test(page.url()), page.url()); assert(await page.locator('#nav a').count()); dit('la fenêtre refuse les pages extérieures');
  assert.deepEqual(erreurs, []); dit('aucune erreur dans la page');
  await fermer(); dit('fermé'); await attendre(2000);
  page = await lancer(exe); await page.click('a[href="#journal"]');
  await page.locator('#vue .jr', { hasText: 'Décision d’essai : é à ç €' }).waitFor({ timeout: 10000 }); dit('réponses retrouvées à la réouverture');
  const second = spawn(exe, { stdio: 'ignore' }); await Promise.race([new Promise((r) => second.once('exit', r)), attendre(8000).then(() => { throw new Error('Deux fenêtres'); })]); dit('un second lancement ne crée pas de double');
  await fermer(); await attendre(1500);
  execFileSync(path.join(lieu, 'uninstall.exe'), ['/S']); await jusqua(() => !fs.existsSync(exe), 'la désinstallation'); dit('désinstallé ; réponses ' + (fs.existsSync(reponses) ? 'conservées' : 'effacées'));
  process.exit(0);
})().catch((e) => { console.error('✗', e); try { photo('echec.png'); } catch {} process.exit(1); });
