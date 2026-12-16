<p align="center"><img src="app/assets/logo.svg" width="128" alt="Logo do MamuteSQL"></p>

# MamuteSQL

🇧🇷 *Orgulho de ser brasileiro.*

Cliente SQL open source, rápido e minimalista para PostgreSQL, feito em Rust. Linux primeiro, multiplataforma por projeto.

> **Status: desenvolvimento inicial (pré-alfa).** Ainda não há nada utilizável. O andamento está em [docs/plans/001-core.md](docs/plans/001-core.md).

## Objetivos
- Interface minimalista em preto puro; o editor SQL ocupa quase toda a janela.
- Vários bancos do mesmo servidor numa única tela de registro, com **alias** para servidores e bancos.
- Abas de consulta como num navegador, autocompletar com base no schema, parâmetros `:nome` com prefixo configurável.
- Exportar resultados para XLSX, CSV, JSON e outros.
- Duplicar tabelas, views, procedures e outros objetos.
- Assistente de IA opcional pelo seu Claude Code ou OpenAI Codex (CLI, sem custo de API por padrão); só metadados do schema são compartilhados, nunca os dados.
- PostgreSQL 9.6 em diante primeiro; outros bancos depois, por uma interface de drivers.

## Licença
[Apache-2.0](LICENSE).
