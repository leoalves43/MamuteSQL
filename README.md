<p align="center"><img src="app/assets/logo.svg" width="128" alt="Logo do MamuteSQL"></p>

# MamuteSQL

🇧🇷 *Orgulho de ser brasileiro.*

Cliente SQL open source, rápido e minimalista para PostgreSQL, feito em Rust. Linux primeiro, multiplataforma por projeto.

English: [README.en.md](README.en.md)

> **Versão 2.8.0.** Testado contra PostgreSQL 9.6 e 17. Pacotes para Debian/Ubuntu, Fedora, Arch Linux e instalador para Windows.

## Recursos
- Vários bancos de um mesmo servidor numa única tela, com **alias** para servidores e bancos; túnel SSH opcional.
- Abas de consulta como num navegador, autocompletar com base no schema, parâmetros `:nome` com prefixo configurável, F9 para executar, Ctrl+Shift+F para formatar.
- Resultados com ordenação e filtro no cliente, visualizador de células (JSON, imagens, bytea) e exportação para XLSX, CSV, JSON, PDF e outros.
- Plano de consulta (EXPLAIN / ANALYZE) em árvore legível.
- Editor de tabelas, views, funções, procedures, sequences, tipos e domínios: sempre mostra o script antes de aplicar.
- Duplicar objetos, manutenção, papéis e permissões, gerenciador de instância (sessões e locks).
- Backup e restauração (`.dump` e `.sql`), sem instalar nada: `pg_dump`, `pg_restore` e `psql` vêm junto.
- Histórico de consultas e favoritos; tema claro/escuro; interface em português e inglês.
- Assistente de IA opcional pelo seu Claude Code ou OpenAI Codex (CLI, sem custo de API por padrão); só metadados do schema são compartilhados, nunca os dados.

## Instalação (Linux)
Baixe o AppImage ou o `.deb` na página de [Releases](https://github.com/leoalves43/MamuteSQL/releases).
```sh
chmod +x MamuteSQL_2.8.0_amd64.AppImage && ./MamuteSQL_2.8.0_amd64.AppImage
```

## Compilar
Stack: núcleo em Rust (`crates/`), UI com [Tauri 2](https://tauri.app) e editor CodeMirror 6.
```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cd app && npm ci && npm test && npx tauri build
```

## Documentação
Comece por [docs/INDEX.md](docs/INDEX.md). Os tokens de design estão em [DESIGN.md](DESIGN.md). Contribuições: [CONTRIBUTING.md](CONTRIBUTING.md).

## Licença
[Apache-2.0](LICENSE). Os pacotes incluem as ferramentas cliente do PostgreSQL (licença PostgreSQL) e, no Windows, as bibliotecas de que elas dependem; as licenças acompanham em `pgtools/`. Sem vínculo com DBeaver, Beekeeper Studio, JetBrains DataGrip ou EMS; os nomes de produtos pertencem aos seus donos.

Desenvolvido por **LeoAlves43**.
