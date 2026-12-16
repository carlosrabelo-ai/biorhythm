# Biorhythm

Calculadora de biorritmo que computa os ciclos físico, emocional e intelectual a partir de uma data de nascimento.

## Destaques

- Calcula os três ciclos do biorritmo: físico (23 dias), emocional (28 dias) e intelectual (33 dias)
- Aceita datas no formato AAAA-MM-DD (ISO 8601)
- Rejeita datas inválidas e datas de nascimento no futuro
- Retorna os valores como porcentagens entre -100 e +100
- Referência opcional `--as-of` para cálculos determinísticos
- Escrito em Rust com verificações de qualidade via Cargo, rustfmt e clippy
- Binário instalável via `make install` e empacotamento `.deb` via `make package`

## Pré-requisitos

- **Toolchain Rust (Cargo e rustc)** — necessária para compilar a partir do código-fonte; [instalar via rustup](https://rustup.rs/)
- **dpkg-deb** — opcional, necessário apenas para `make package` / `make deb`

## Instalação

### Compilar a partir do Código-Fonte

```bash
git clone https://github.com/carlosrabelo/biorhythm.git
cd biorhythm
make build
```

Instale em `~/.local/bin` (padrão), ou defina `PREFIX` para um prefixo personalizado. A instalação em todo o sistema é feita via `.deb`:

```bash
make install
make uninstall
make package   # gera o .deb em dist/
sudo dpkg -i dist/*.deb
```

## Uso

```bash
./target/release/biorhythm 2000-01-01 --as-of 2000-01-12
# Physical biorhythm     : 13.62
# Emotional biorhythm    : 62.35
# Intellectual biorhythm : 86.60
```

Omita `--as-of` para usar hoje como data de referência:

```bash
./target/release/biorhythm 2000-01-01
```

Ou após `make install`:

```bash
biorhythm 2000-01-01
biorhythm 2000-01-01 --as-of 2020-06-15
```

## Estrutura do Projeto

```
biorhythm/           # Pacote Cargo em Rust (Cargo.toml, fontes, testes)
.cargo/              # Configuração do Cargo apontando target/ para a raiz
.make/               # Scripts de automação
Makefile             # Makefile orquestrador na raiz
```

## Desenvolvimento

```bash
make build             # Compila em release em target/release/biorhythm
make test              # Executa cargo test
make quality           # Formatação, clippy e testes
make install           # Instala o binário em ~/.local/bin
make uninstall         # Remove de ~/.local/bin
make package           # Gera .deb em dist/ (binário em /usr/bin)
make deb               # Alias para package
```

## Licença

Este projeto está licenciado sob a Licença MIT — veja [LICENSE](LICENSE) para detalhes.
