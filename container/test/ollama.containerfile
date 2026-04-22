ARG OLLAMA_VERSION=0.20.2

FROM ollama/ollama:${OLLAMA_VERSION} AS ollama

RUN apt update && \
    apt install -y curl
