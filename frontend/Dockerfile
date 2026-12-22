FROM node:22-bookworm-slim

RUN npm i -g pnpm@10.29.2

WORKDIR /app

COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

COPY . .

# API_URL is baked into the build by next.config.ts rewrites.
ARG API_URL=http://backend:8787
ARG NEXT_PUBLIC_SOURCE_URL=https://github.com/Iweisc/splee
ENV API_URL=$API_URL NEXT_PUBLIC_SOURCE_URL=$NEXT_PUBLIC_SOURCE_URL

RUN pnpm build

ENV NODE_ENV=production
EXPOSE 3333
CMD ["pnpm", "start"]
