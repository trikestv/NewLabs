# Site et serveur NewLabs dans une seule image. À lancer depuis la racine du dépôt : docker compose -f apps/server/compose.yml up -d --build
FROM node:24-slim AS site
WORKDIR /app
COPY package.json package-lock.json tsconfig.json newlabs.config.json ./
COPY apps/web/package.json apps/web/
COPY apps/server/package.json apps/server/
COPY apps/desktop/package.json apps/desktop/
COPY packages packages
RUN npm ci --no-audit --no-fund
COPY apps/web apps/web
COPY apps/server/src/projet.mjs apps/server/src/projet.d.mts apps/server/src/
ARG NEWLABS_SERVER=
RUN NEWLABS_SERVER="$NEWLABS_SERVER" npm run build

FROM node:24-slim
WORKDIR /app/apps/server
COPY apps/server/package.json ./
RUN npm install --omit=dev --no-audit --no-fund && mkdir -p /donnees /sauvegardes && chown node:node /donnees /sauvegardes
COPY apps/server/src src
COPY --from=site /app/apps/web/dist /site
ENV NODE_ENV=production PORT=8787 NEWLABS_DATA=/donnees NEWLABS_SITE=/site
USER node
VOLUME /donnees
EXPOSE 8787
HEALTHCHECK --interval=60s --timeout=5s CMD node -e "fetch('http://127.0.0.1:8787/api/v1/health').then(r=>process.exit(r.ok?0:1),()=>process.exit(1))"
CMD ["node", "src/main.mjs"]
