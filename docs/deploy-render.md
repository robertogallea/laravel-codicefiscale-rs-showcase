# Deploy su Render

Passaggi manuali, da fare una sola volta, per mettere online Codice Fiscale Studio · Rust. Dopo questi, ogni push su `main` ripubblica l'immagine e rilancia il deploy, e ogni lunedì alle 04:00 UTC il dataset dei luoghi di nascita viene ricostruito.

## Come funziona

- `.github/workflows/deploy.yml` (push su `main`) e `.github/workflows/refresh.yml` (settimanale, più avvio manuale) chiamano `publish-and-deploy.yml`: costruisce l'immagine, la pubblica su `ghcr.io/robertogallea/laravel-codicefiscale-rs-showcase` (tag `latest` e SHA del commit) e chiama il deploy hook di Render con `imgURL` impostato sul digest appena pubblicato. I servizi Render basati su immagine non si aggiornano da soli, e un tag `latest` non cambierebbe riferimento: per questo si passa il digest.
- Il refresh settimanale ricostruisce lo stadio `dataset` del `Dockerfile` senza cache, così scarica di nuovo i file da `anpr-sources`, la release che il workflow del sito PHP aggiorna alle 03:00 UTC.
- Se il segreto `RENDER_DEPLOY_HOOK_URL` manca, l'immagine viene comunque pubblicata (il primo push deve creare il pacchetto GHCR) e l'ultimo passaggio fallisce con un messaggio che nomina il segreto.
- Con la rubrica People (SQLite), l'immagine imposta già `DB_CONNECTION` e `DATABASE_URL` (file in `storage/app`) e l'entrypoint, a ogni avvio, esegue `migrate` e il seeder `people`: il disco gratuito di Render è effimero, quindi il database si ricrea da zero e i tre profili di esempio tornano sempre, mai duplicati. Non serve alcuna variabile in `render.yaml`.

## Passaggi

1. **Pubblicare la prima immagine.** Lanciare `Deploy` da Actions (Run workflow) o fare un push su `main`. Senza il segreto il workflow pubblica l'immagine e poi fallisce nell'ultimo passaggio: è previsto, serve a creare il pacchetto GHCR.
2. **Rendere pubblico il pacchetto GHCR.** Profilo GitHub, Packages, `laravel-codicefiscale-rs-showcase`, Package settings, Change visibility, Public. Render scarica l'immagine senza credenziali.
3. **Creare il servizio dal Blueprint.** Su Render: New, Blueprint, scegliere questo repository. Legge `render.yaml` e crea il web service gratuito `laravel-codicefiscale-rs-showcase` con health check `/up` e le variabili d'ambiente (`APP_KEY` è generata da Render, l'entrypoint aggiunge il prefisso `base64:`; `APP_URL` è l'URL pubblico del servizio, vedi sotto).
4. **Salvare il deploy hook.** Nel servizio: Settings, Deploy Hook, copiare l'URL. Su GitHub: Settings, Secrets and variables, Actions, New repository secret, nome `RENDER_DEPLOY_HOOK_URL`.
5. **Lanciare di nuovo il deploy.** Actions, `Deploy`, Run workflow. Verificare che l'URL pubblico risponda su `/` e `/up`.
6. **Collegare i due siti.** Se l'URL del sito PHP cambia, aggiornare `SHOWCASE_TWIN_URL` nelle variabili d'ambiente del servizio Render.

## Segreti e variabili

| Dove | Nome | Valore |
| --- | --- | --- |
| Segreto del repository GitHub | `RENDER_DEPLOY_HOOK_URL` | deploy hook del servizio Render |
| Render (da `render.yaml`) | `APP_KEY` | generata da Render |
| Render (da `render.yaml`) | `APP_URL` | URL pubblico del servizio, `https://laravel-codicefiscale-rs-showcase.onrender.com` |
| Render (da `render.yaml`) | `SHOWCASE_TWIN_URL` | URL pubblico del sito PHP gemello |

Il token `GITHUB_TOKEN` dei workflow basta per pubblicare su GHCR, non serve altro.

## APP_URL e l'errore 400

Fuori dagli ambienti `local` e `testing` il middleware `TrustHosts` di Laravel for Rust accetta solo l'host di `APP_URL` (e i suoi sottodomini) e risponde `400 Bad Request` a qualunque altro header `Host`. Senza `APP_URL` l'unico host fidato è `localhost`: dietro il proxy di Render ogni pagina risponde 400, tranne `/up`, che non passa dal controllo, per cui l'health check resta verde e il guasto passa inosservato.

`render.yaml` imposta `APP_URL=https://laravel-codicefiscale-rs-showcase.onrender.com`. Un servizio già creato dal Blueprint prima di questa variabile non la riceve da solo: nel servizio, Environment, Add Environment Variable, `APP_URL` con quel valore, poi Save, rebuild and deploy. Con un dominio personalizzato, `APP_URL` deve essere l'URL di quel dominio. Non si disattiva il controllo (niente `trust_hosts(["*"])`): si configura `APP_URL`.

All'avvio l'entrypoint scrive un avviso su stderr se `APP_ENV=production` e `APP_URL` non è impostata. `scripts/smoke-image.sh` (job `image` della CI) legge `APP_URL` da `render.yaml`, avvia il container in produzione con quel valore, invia l'header `Host` corrispondente come fa il proxy e verifica che `/`, `/up` e (quando l'immagine ha la rubrica) `/people` rispondano 200 e che un `Host` estraneo riceva 400.
