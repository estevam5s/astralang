# Guia de Instalação - AstraLang

## Requisitos do Sistema

### Hardware Mínimo
- Processador: x86_64 ou ARM64
- RAM: 4GB
- Espaço em disco: 500MB

### Software Necessário

#### macOS
```bash
# Install Homebrew (se não tiver)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install LLVM/Clang
brew install llvm
```

#### Linux (Ubuntu/Debian)
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install LLVM
sudo apt-get install llvm clang
```

#### Windows (WSL)
```bash
# Install WSL2
wsl --install

# Dentro do WSL, seguir instruções do Linux
```

## Compilação do Compilador

### Passo 1: Clone o Repositório

```bash
git clone https://github.com/astralang/astralang.git
cd astralang
```

### Passo 2: Compile o Compilador

```bash
cd compiler
cargo build --release
```

### Passo 3: Configure o PATH

Adicione ao seu `~/.bashrc`, `~/.zshrc` ou equivalente:

```bash
export ASTRALANG_HOME="/caminho/para/astralang"
export PATH="$PATH:$ASTRALANG_HOME/compiler/target/release"
```

Ou crie um alias:

```bash
alias astrac="$ASTRALANG_HOME/compiler/target/release/astrac"
```

### Passo 4: Verifique a Instalação

```bash
astrac --version
astrac --help
```

## Atualização do Compilador

```bash
cd astralang
git pull
cd compiler
cargo build --release
```

## Configuração de Ambiente

### Variáveis de Ambiente

| Variável | Descrição | Padrão |
|----------|-----------|--------|
| `ASTRALANG_HOME` | Diretório raiz do AstraLang | - |
| `ASTRALANG_LIB` | Caminho para bibliotecas | `$ASTRALANG_HOME/stdlib` |
| `ASTRALANG_TARGET` | Target de compilação | Host atual |

### Arquivo de Configuração

Crie `~/.astralang/config.toml`:

```toml
[build]
optimization = 2
target = "x86_64-apple-darwin"

[paths]
stdlib = "/path/to/stdlib"
output = "./target"

[features]
experimental = false
```

## Solução de Problemas

### Erro: "LLVM not found"

Certifique-se que LLVM está instalado e no PATH:

```bash
# Verificar LLVM
llvm-config --version

# Se não encontrar, adicione ao PATH
export PATH="/opt/homebrew/opt/llvm/bin:$PATH"  # macOS
export PATH="/usr/lib/llvm-14/bin:$PATH"  # Linux
```

### Erro: "Cargo not found"

Instale Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### Erro de Compilação

Limpe e recompile:

```bash
cd compiler
cargo clean
cargo build --release
```

## Instalação via Homebrew (Em breve)

```bash
brew install astralang
```

## Docker

```bash
# Build da imagem
docker build -t astralang:latest .

# Executar
docker run -it astralang:latest
```

## Próximos Passos

Após a instalação, vá para:
- [Primeiros Passos](getting-started.md)
- [Tutorial](tutorial.md)
- [Exemplos](examples.md)
