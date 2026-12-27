#!/usr/bin/env bash
# Installe ou met à jour le serveur NewLabs. Ne supprime jamais rien : un réglage ou une donnée déjà là est gardé.
#   ./installer.sh verifie                                    regarde la machine, sans rien changer
#   ./installer.sh --domaine studio.exemple.fr --admin pseudo HTTPS automatique (ports 80 et 443 libres)
#   ./installer.sh --domaine studio.exemple.fr --admin pseudo --tunnel     par un tunnel Cloudflare (jeton demandé)
#   ./installer.sh --domaine studio.exemple.fr --admin pseudo --proxy      derrière un proxy HTTPS que tu as déjà
set -euo pipefail
ici=$(cd "$(dirname "$0")" && pwd); cd "$ici"; mode=https; domaine=''; admin=''
dit() { printf '%s\n' "$*"; }; lit() { if [ -f .env ]; then sed -n "s/^$1=//p" .env | tail -1; fi; }
stop() { printf 'Arrêt : %s\n' "$*" >&2; exit 1; }
port=${NEWLABS_PORT:-$(lit NEWLABS_PORT)}; port=${port:-1506}
a() { command -v "$1" >/dev/null 2>&1; }
pris() { if a ss; then ss -ltnH "( sport = :$1 )" 2>/dev/null | grep -q .; else (exec 3<>"/dev/tcp/127.0.0.1/$1") 2>/dev/null; fi; }
verifie() {
  dit "Système    : $(. /etc/os-release 2>/dev/null && echo "$PRETTY_NAME" || uname -sr), $(uname -m), $(nproc) cœur(s)"
  dit "Mémoire    : $(free -h 2>/dev/null | awk '/^Mem/{print $2" au total, "$7" libres"}')"
  dit "Disque     : $(df -h "$ici" | awk 'NR==2{print $4" libres sur "$2}')"
  if a docker; then dit "Docker     : $(docker --version | cut -d, -f1)$(docker compose version >/dev/null 2>&1 && echo ', compose présent' || echo ', compose ABSENT')$(docker info >/dev/null 2>&1 || echo ', mais pas de droit de l’utiliser (essaie avec sudo)')"; else dit "Docker     : absent. Voir https://docs.docker.com/engine/install/"; fi
  a node && dit "Node       : $(node -v)"
  for p in 80 443 "$port"; do pris "$p" && dit "Port $p : occupé$(a ss && [ "$(id -u)" = 0 ] && ss -ltnpH "( sport = :$p )" | sed -n 's/.*users:(("\([^"]*\)".*/ par \1/p' | head -1)" || dit "Port $p : libre"; done
  if a ufw; then dit "Pare-feu   : $(ufw status 2>/dev/null | head -1 || echo 'ufw, état lisible en root')"; fi
  [ -f .env ] && dit "Réglages   : déjà là (apps/server/.env)" || dit "Réglages   : aucun, première installation"
}
[ "${1:-}" = verifie ] && { verifie; exit 0; }
while [ $# -gt 0 ]; do case "$1" in --domaine) domaine=${2:?}; shift 2;; --admin) admin=${2:?}; shift 2;; --tunnel) mode=tunnel; shift;; --proxy) mode=proxy; shift;; *) stop "option inconnue : $1";; esac; done
a docker && docker compose version >/dev/null 2>&1 || stop "il faut Docker avec compose : https://docs.docker.com/engine/install/"
docker info >/dev/null 2>&1 || stop "Docker ne répond pas à ce compte. Relance avec sudo."
[ -n "$domaine" ] || domaine=$(lit NEWLABS_DOMAINE); [ -n "$admin" ] || admin=$(lit NEWLABS_ADMIN)
[ -n "$domaine" ] || stop "donne ton domaine : --domaine studio.exemple.fr"
[[ "$domaine" =~ ^[A-Za-z0-9.-]+$ ]] || stop "ce domaine est illisible"; [[ "$admin" =~ ^[A-Za-z0-9_.-]{3,24}$ ]] || stop "donne le pseudo de l’administrateur : --admin pseudo"
marche=$(docker compose ps -q newlabs 2>/dev/null || true); caddy=$(docker compose --profile https ps -q caddy 2>/dev/null || true)
[ -n "$marche" ] || ! pris "$port" || stop "le port $port est déjà utilisé par autre chose. Rien n’a été touché. Choisis-en un autre : NEWLABS_PORT=1507 ./installer.sh …"
if [ "$mode" = https ] && [ -z "$caddy" ]; then for p in 80 443; do ! pris "$p" || stop "le port $p est occupé (un autre site ?). Rien n’a été touché. Utilise --proxy avec ce serveur web, ou --tunnel."; done; fi
umask 077; regle() { touch .env; grep -q "^$1=" .env || printf '%s=%s\n' "$1" "$2" >> .env; }
change() { touch .env; if grep -q "^$1=" .env; then t=$(mktemp); sed "s|^$1=.*|$1=$2|" .env > "$t"; cat "$t" > .env; rm -f "$t"; else printf '%s=%s\n' "$1" "$2" >> .env; fi; }
change NEWLABS_DOMAINE "$domaine"; change NEWLABS_URL "https://$domaine"; change NEWLABS_ADMIN "$admin"; change NEWLABS_MODE "$mode"; change NEWLABS_PORT "$port"; regle NEWLABS_QUOTA_MO 2000; regle NEWLABS_STRIPE_KEY ''; regle NEWLABS_STRIPE_WEBHOOK ''; regle NEWLABS_SAUVEGARDES "$ici/sauvegardes"
if [ "$mode" = tunnel ] && [ -z "$(lit NEWLABS_TUNNEL)" ]; then read -rsp "Jeton du tunnel Cloudflare (il ne s’affiche pas) : " jeton; echo; [ -n "$jeton" ] || stop "il faut un jeton"; change NEWLABS_TUNNEL "$jeton"; unset jeton; fi
s=$(lit NEWLABS_SAUVEGARDES); mkdir -p "$s"
if [ -n "$marche" ]; then dit "Copie des données avant la mise à jour…"; docker compose exec -T newlabs node src/outils.mjs sauvegarde /sauvegardes >/dev/null; fi
dit "Construction (quelques minutes la première fois)…"; case "$mode" in https) P=(--profile https);; tunnel) P=(--profile tunnel);; *) P=();; esac
docker compose build newlabs
# Le serveur tourne sans droits, sous le numéro 1000 : le dossier des sauvegardes doit lui appartenir.
docker run --rm -u 0 --entrypoint sh -v "$s:/s" newlabs-serveur -c 'chown 1000 /s && chmod 750 /s'
docker compose "${P[@]}" up -d --remove-orphans
for i in $(seq 1 60); do curl -fsS -m 3 "http://127.0.0.1:$port/api/v1/health" >/dev/null 2>&1 && break; [ "$i" -lt 60 ] || { docker compose logs --tail 40 newlabs; stop "le serveur ne répond pas"; }; sleep 2; done; dit "Le serveur tourne."
if [ "$mode" = proxy ]; then dit "Dans ton proxy : https://$domaine vers http://127.0.0.1:$port, avec les en-têtes X-Forwarded-For et X-Forwarded-Proto, et les WebSockets."; else ok=''; for i in $(seq 1 30); do r=$(curl -fsS -m 5 ${NEWLABS_ESSAI:+-k} "https://$domaine/api/v1/health" 2>/dev/null || true); case "$r" in *'"ok":true'*) case "$r" in *ferme*) ;; *) ok=1; break;; esac;; esac; sleep 3; done; [ -n "$ok" ] && dit "HTTPS en place : https://$domaine" || dit "https://$domaine ne répond pas encore. Vérifie que le domaine pointe vers cette machine, puis : ./nl etat"; fi
cat <<F

Reste à faire :
  1. Ouvre https://$domaine et crée le compte « $admin » en premier : il devient administrateur.
  2. Surveillance et sauvegarde automatiques :  ./nl automatique
  3. Pare-feu : seuls SSH$([ "$mode" = https ] && echo ', 80 et 443' ) doivent être ouverts. Le port $port n’écoute que sur cette machine.
  4. Donne cette adresse aux applications : NEWLABS_SERVER=https://$domaine (voir README.md).
F
