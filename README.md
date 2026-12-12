# pcdiag 🩺

[![CI](https://github.com/Sparrowcide05-cay/pcdiag/actions/workflows/ci.yml/badge.svg)](https://github.com/Sparrowcide05-cay/pcdiag/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Plataformas](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-suportado-blue)
![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-green)

**Diagnóstico rápido de computadores pela linha de comando, feito em Rust para
assistência técnica.**

Na bancada, todo atendimento começa com as mesmas perguntas: qual processador e
quanta RAM o PC tem, se o disco está cheio, se o sistema está num HDD, se a
temperatura está alta. O `pcdiag` responde tudo isso em menos de um segundo e
gera um relatório que pode ser anexado à **ordem de serviço** do cliente.

## Funcionalidades

- **Hardware:** sistema operacional, processador, memória RAM e swap, placas de vídeo e discos.
- **Saúde:** temperaturas dos sensores, uso de CPU, RAM e disco, e os processos que mais consomem memória.
- **Diagnóstico automático:** alertas classificados em `INFO`, `ATENÇÃO` e `CRÍTICO`. Por exemplo: disco quase cheio, superaquecimento, sistema em HDD, pouca RAM ou swap alto.
- **Três formatos:** texto com barras de uso (terminal), **Markdown** (para anexar à OS) e **JSON** (para integrar com outros sistemas).
- **Pronto para scripts:** o código de saída indica a gravidade (`0` ok, `1` atenção, `2` crítico, `3` erro).
- **Multiplataforma:** testado no CI em Windows, Linux e macOS.

## Exemplo

```text
$ pcdiag --os 1234 --cliente "Maria"
────────────────────────────────────────────────────────────
 PCDIAG · relatório de diagnóstico
────────────────────────────────────────────────────────────
 OS nº 1234
 Cliente: Maria

▌ Processador
 AMD Ryzen 7 5700G with Radeon Graphics
 8 núcleos / 16 threads · 3800 MHz · uso 7%

▌ Memória
 RAM  9.8 GiB / 15.9 GiB  [████████████░░░░░░░░] 62%

▌ Armazenamento
 C:\  HDD    21.3 GiB livres de 465.8 GiB  [███████████████████░] 95%

▌ Diagnóstico
 [CRÍTICO] Disco C:\: 95% cheio (só 21.3 GiB livres). Libere espaço com urgência.
 [INFO] Disco C:\: Sistema em HDD. Trocar por SSD deixa o PC bem mais rápido.
```

*Saída resumida, só para ilustrar o formato.*

## Instalação

**Binário pronto:** baixe o `.exe` (Windows) ou o binário de Linux em
[Releases](../../releases).

**A partir do código** (precisa do [Rust](https://rustup.rs)):

```bash
git clone https://github.com/Sparrowcide05-cay/pcdiag
cd pcdiag
cargo install --path .
```

## Uso

```bash
pcdiag                                   # relatório no terminal
pcdiag --os 1234 --cliente "Maria"       # cabeçalho com a ordem de serviço
pcdiag -f markdown -s OS-1234.md         # salva em Markdown para anexar à OS
pcdiag -f json | jq '.alertas'           # JSON para outros programas
pcdiag --temp-atencao 75 --disco-atencao 80   # limites personalizados
```

| Opção | Descrição | Padrão |
|---|---|---|
| `-f, --formato` | `texto`, `markdown` ou `json` | `texto` |
| `-s, --saida` | Arquivo de destino | tela |
| `--os` | Número da ordem de serviço | – |
| `--cliente` | Nome do cliente | – |
| `--top` | Quantidade de processos listados | `5` |
| `--temp-atencao` | Temperatura de alerta (°C) | `80` |
| `--disco-atencao` | Uso de disco de alerta (%) | `85` |

## Arquitetura

```
src/
├── main.rs     # linha de comando (clap) e códigos de saída
├── coleta.rs   # leitura do hardware com a crate sysinfo
├── modelo.rs   # estruturas de dados e formatação (bytes, tempo)
├── analise.rs  # regras de diagnóstico → alertas
└── saida.rs    # texto, Markdown e JSON
```

A coleta (que depende do sistema operacional) fica separada da análise e da
saída, que são **funções puras**. Assim, as regras de diagnóstico são testadas
com relatórios montados à mão, sem depender da máquina onde os testes rodam.

```bash
cargo test     # 14 testes unitários
cargo clippy --all-targets -- -D warnings
```

## Roadmap

- [ ] Saúde do disco via S.M.A.R.T.
- [ ] Nível de desgaste da bateria em notebooks
- [ ] Exportar o relatório em PDF com o logo da assistência

## Licença

[MIT](LICENSE) © Cayo José César Santos Cortes
