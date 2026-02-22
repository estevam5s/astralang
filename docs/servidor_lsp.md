# Servidor LSP - Language Server Protocol

## O que é o LSP?

O **Language Server Protocol (LSP)** é um protocolo de comunicação padronizado desenvolvido pela Microsoft que permite que editores de código e ferramentas de desenvolvimento se comuniquem com servidores de linguagem de forma eficiente.

### Por que usar LSP?

Antes do LSP, cada editor de código precisava implementar seu próprio suporte para cada linguagem de programação. Isso significava:

- **Duplicação de esforços**: Funcionalidades como autocomplete, ir para definição, e refatoração precisavam ser reimplementadas para cada editor
- **Inconsistência**: O comportamento podia variar entre editores
- **Manutenção difícil**: Atualizações na linguagem precisavam ser propagadas para múltiplos plugins

Com o LSP:
- **Um único servidor** serve múltiplos editores
- **Experiência consistente** em todas as ferramentas
- **Desenvolvimento facilitado** para novas linguagens

### Como o LSP funciona?

```
┌──────────────┐     JSON-RPC 2.0     ┌──────────────┐
│   Editor     │ ◄──────────────────► │ Servidor LSP │
│  (Cliente)   │                      │  (AstraLang) │
└──────────────┘                      └──────────────┘
```

1. O **cliente** (seu editor) inicia o servidor LSP como um processo separado
2. O servidor lê arquivos fonte e faz análise
3. Quando você edita, o cliente envia notificações ao servidor
4. O servidor responde com resultados (diagnósticos, completions, etc)

## Arquitetura do Servidor LSP AstraLang

### Funcionalidades Implementadas

O servidor LSP do AstraLang oferece as seguintes capacidades:

| Capacidade | Descrição | Status |
|------------|-----------|--------|
| `textDocumentSync` | Sincronização de documentos | ✅ Completo |
| `completionProvider` | Auto-completar código | ✅ Completo |
| `definitionProvider` | Ir para definição | ✅ Completo |
| `referencesProvider` | Encontrar referências | ✅ Completo |
| `hoverProvider` | Informações sobre código | ✅ Completo |
| `diagnosticProvider` | Relatório de erros | ✅ Completo |

### Mensagens Suportadas

#### Inicialização
```json
{
  "jsonrpc": "2.0",
  "id": 0,
  "method": "initialize",
  "params": { ... }
}
```

#### Documentos
- `textDocument/didOpen` - Notifica abertura de arquivo
- `textDocument/didChange` - Notifica alterações
- `textDocument/didSave` - Notifica salvamento
- `textDocument/didClose` - Notifica fechamento

#### Consultas
- `textDocument/completion` - Solicita completion
- `textDocument/definition` - Solicita definição
- `textDocument/references` - Solicita referências
- `textDocument/hover` - Solicita informações hover

---

## Como Usar

### 1. Compilando o Servidor

Primeiro, compile o compilador com suporte a LSP:

```bash
cd astralang/compiler
cargo build --release
```

O executável será criado em `target/release/astrac` (ou `target/debug/astrac` para versão de debug).

### 2. Iniciando o Servidor Manualmente

```bash
./target/release/astrac lsp
```

O servidor irá iniciar e aguardar conexões na entrada padrão (stdin).

### 3. Configuração por Editor

---

## Visual Studio Code

### Instalação Manual

1. **Crie a estrutura de diretórios**:
   ```bash
   mkdir -p ~/.vscode/extensions/astralang.language
   ```

2. **Crie o arquivo `package.json`** em `~/.vscode/extensions/astralang.language/package.json`:

   ```json
   {
     "name": "astralang-language",
     "displayName": "AstraLang Language Support",
     "description": "Language support for AstraLang",
     "version": "0.1.0",
     "publisher": "astralang",
     "engines": {
       "vscode": "^1.70.0"
     },
     "categories": [
       "Programming Languages"
     ],
     "contributes": {
       "languages": [{
         "id": "astralang",
         "aliases": ["AstraLang", "astra"],
         "extensions": [".astra"],
         "configuration": "./language-configuration.json"
       }],
       "grammars": [{
         "language": "astralang",
         "scopeName": "source.astra",
         "path": "./syntaxes/astra.tm"
       }],
       "configurationDefaults": {
         "editor.formatOnSave": false
       }
     }
   }
   ```

3. **Crie `language-configuration.json`**:

   ```json
   {
     "comments": {
       "lineComment": "//",
       "blockComment": ["/*", "*/"]
     },
     "brackets": [
       ["{", "}"],
       ["[", "]"],
       ["(", ")"]
     ],
     "autoClosingPairs": [
       ["{", "}"],
       ["[", "]"],
       ["(", ")"],
       ["\"", "\""],
       ["'", "'"]
     ],
     "surroundingPairs": [
       ["{", "}"],
       ["[", "]"],
       ["(", ")"],
       ["\"", "\""],
       ["'", "'"]
     ]
   }
   ```

4. **Crie o arquivo de configuração do cliente LSP** em `~/.vscode/extensions/astralang.language/extension.js`:

   ```javascript
   const vscode = require('vscode');
   const path = require('path');
   const { spawn } = require('child_process');

   let serverProcess;

   function startServer() {
       const serverPath = path.join(__dirname, '..', '..', 'astralang', 'compiler', 'target', 'release', 'astrac');
       
       serverProcess = spawn(serverPath, ['lsp'], {
           stdio: ['pipe', 'pipe', 'pipe']
       });

       serverProcess.stderr.on('data', (data) => {
           console.error(`Server: ${data}`);
       });
   }

   function activate(context) {
       startServer();
       
       const client = new vscode.LanguageClient(
           'astralang',
           'AstraLang Language Server',
           {
               run: { command: 'astrac', args: ['lsp'] },
               debug: { command: 'astrac', args: ['lsp'] }
           },
           {
               documentSelector: [{ scheme: 'file', language: 'astralang' }],
               synchronize: {
                   configurationSection: 'astralang'
               }
           }
       );

       context.subscriptions.push(client.start());
   }

   function deactivate() {
       if (serverProcess) {
           serverProcess.kill();
       }
   }

   module.exports = { activate, deactivate };
   ```

5. **Reinicie o VSCode** e a extensão será carregada.

### Instalação com喵vscode

Se preferir usar um atalho, você pode configurar diretamente no VSCode:

1. Abra `settings.json` (Ctrl+Shift+P → "Open Settings (JSON)")
2. Adicione:

```json
{
  "astralang.languageServerPath": "/caminho/para/astralang/compiler/target/release/astrac"
}
```

---

## Neovim

### Usando nvim-lspconfig

1. **Instale o nvim-lspconfig**:
   ```bash
   # Usando packer
   use 'neovim/nvim-lspconfig'
   ```

2. **Configure o LSP no seu `init.lua`**:

   ```lua
   local lspconfig = require('lspconfig')
   
   -- Configurar o servidor AstraLang
   lspconfig.astralang.setup({
       cmd = { '/caminho/para/astralang/compiler/target/release/astrac', 'lsp' },
       filetypes = { 'astra' },
       root_dir = function(fname)
           return lspconfig.util.find_git_ancestor(fname) or vim.loop.cwd()
       end,
       settings = {
           astralang = {}
       },
       on_attach = function(client, bufnr)
           -- Configurar keymaps
           local opts = { noremap=true, silent=true }
           
           -- Go to definition
           vim.api.nvim_buf_set_keymap(bufnr, 'n', 'gd', '<cmd>lua vim.lsp.buf.definition()<CR>', opts)
           
           -- Find references
           vim.api.nvim_buf_set_keymap(bufnr, 'n', 'gr', '<cmd>lua vim.lsp.buf.references()<CR>', opts)
           
           -- Hover information
           vim.api.nvim_buf_set_keymap(bufnr, 'n', 'K', '<cmd>lua vim.lsp.buf.hover()<CR>', opts)
           
           -- Autocomplete
           vim.api.nvim_buf_set_keymap(bufnr, 'i', '<C-Space>', '<cmd>lua vim.lsp.buf.completion()<CR>', opts)
       end
   })
   ```

### Adicionar AstraLang aos tipos de arquivo

```lua
-- Adicionar ao seu init.lua
vim.api.nvim_create_autocmd({ "BufRead", "BufNewFile" }, {
   pattern = "*.astra",
   callback = function()
       vim.bo.filetype = "astra"
   end
})
```

---

## Emacs

### Usando lsp-mode

1. **Instale o lsp-mode**:
   ```elisp
   (use-package lsp-mode
     :ensure t
     :commands lsp)
   ```

2. **Configure no seu `init.el`**:

   ```elisp
   (require 'lsp-mode')
   
   ;; Definir o cliente LSP para AstraLang
   (defgroup astralang nil
     "AstraLang language server"
     :group 'languages)
   
   (defcustom astralang-language-server-executable "/caminho/para/astralang/compiler/target/release/astrac"
     "Path to the AstraLang language server executable."
     :type 'string
     :group 'astralang)
   
   (defcustom astralang-language-server-args '("lsp")
     "Arguments to pass to the AstraLang language server."
     :type 'list
     :group 'astralang)
   
   (lsp-register-client
    (make-lsp-client :new-connection (lsp-stdio-connection
                                     (lambda () (cons astralang-language-server-executable astralang-language-server-args)))
                    :activation-fn (lsp-activate-on "astra")
                    :server-id 'astralang))
   
   ;; Configurar keybindings
   (add-hook 'astralang-mode-hook
     (lambda ()
       (local-set-key (kbd "M-.") 'lsp-find-definition)
       (local-set-key (kbd "M-?") 'lsp-find-references)
       (local-set-key (kbd "C-c C-r") 'lsp-rename)))
   ```

---

## Sublime Text

### Usando LSP

1. **Instale o pacote LSP** via Package Control
2. **Abra Preferences → Package Settings → LSP → Settings**
3. **Adicione a configuração**:

   ```json
   {
       "clients": {
           "astralang": {
               "command": ["/caminho/para/astralang/compiler/target/release/astrac", "lsp"],
               "languages": [{
                   "scopes": ["source.astra"],
                   "syntaxes": ["Packages/AstraLang/AstraLang.sublime-syntax"]
               }],
               "enabled": true
           }
       }
   }
   ```

---

## Atom

### Usando Atom-IDE

1. **Instale os pacotes**:
   - `atom-ide-base`
   - `atom-ide-ui`
   - `language-astralang` (ou crie um)

2. **Configure em `init.coffee`**:

   ```coffe
   atom.config.set('atom-ide-base.flow.binPath', '/caminho/para/astralang/compiler/target/release/astrac')
   ```

---

## Funcionalidades Detalhadas

### Auto-completion

O servidor fornece completion para:

- **Palavras-chave**: `fn`, `let`, `mut`, `if`, `else`, `for`, `while`, `loop`, `return`, `entity`, `struct`, `enum`, `module`, `use`, `pub`, `async`, `spawn`
- **Tipos**: `i8`, `i16`, `i32`, `i64`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `f32`, `f64`, `bool`, `str`, `String`, `char`

**Exemplo de uso**:
```astra
fn main() {
    let x: i32 = 10;  // Digite "i" e veja as sugestões
}
```

### Ir para Definição (Go to Definition)

Permite navegar para a definição de:
- Variáveis
- Funções
- Tipos
- Structs/Entities

**Keymaps por editor**:
- VSCode: `F12` ou `Ctrl+Click`
- Neovim: `gd`
- Emacs: `M-.`

### Encontrar Referências

Mostra todos os lugares onde um símbolo é utilizado.

**Keymaps por editor**:
- VSCode: `Shift+F12`
- Neovim: `gr`
- Emacs: `M-?`

### Hover

Exibe informações sobre o símbolo sob o cursor, incluindo:
- Tipo
- Documentação
- Origem

**Keymaps por editor**:
- VSCode: `Ctrl+Shift+Space`
- Neovim: `K`
- Emacs: `C-c C-d`

### Diagnósticos

O servidor reporta erros de:
- **Análise léxica**: Caracteres inválidos
- **Análise sintática**: Erros de parsing
- **Análise semântica**: Variáveis não declaradas
- **Verificação de tipos**: Tipos incompatíveis

Os erros aparecem como sublinhados ondulados no editor.

---

## Solução de Problemas

### Servidor não inicia

**Problema**: O servidor não inicia ou fecha imediatamente

**Soluções**:
1. Verifique se o caminho está correto:
   ```bash
   ./target/release/astrac lsp
   ```

2. Verifique se há erros de dependências:
   ```bash
   ldd ./target/release/astrac
   ```

3. Execute em modo debug:
   ```bash
   RUST_BACKTRACE=1 ./target/release/astrac lsp
   ```

### Completions não aparecem

**Verificações**:
1. O arquivo tem extensão `.astra`?
2. O servidor está rodando? (veja a aba "Output" → "Language Server")
3. O tipo de arquivo está reconhecido?

### Erros de conexão

**Problema**: "Connection to server was closed"

**Soluções**:
1. Reinicie o servidor
2. Verifique a porta/stdio
3. Atualize o plugin do editor

---

## API de Referência

### Protocolo JSON-RPC

O servidor usa JSON-RPC 2.0 sobre stdio:

#### Request
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "textDocument/completion",
  "params": {
    "textDocument": { "uri": "file:///path/to/file.astra" },
    "position": { "line": 10, "character": 5 }
  }
}
```

#### Response
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "isIncomplete": false,
    "items": [
      { "label": "fn", "detail": "Function declaration" },
      { "label": "let", "detail": "Variable declaration" }
    ]
  }
}
```

---

## Contribuindo

Para expandir o servidor LSP:

1. **Adicione novas capacidades** em `compiler/src/lsp.rs`
2. **Implemente novos métodos** de resposta
3. **Adicione testes** de integração

### Estrutura do Código

```rust
// compiler/src/lsp.rs
pub struct LspServer {
    document_cache: Mutex<HashMap<String, String>>,
    ast_cache: Mutex<HashMap<String, ASTNode>>,
}

// Métodos principais
fn handle_message()    // Processa mensagens
fn initialize_response()  // Responde a inicialização
fn completion_response()  // Responde a completion
fn definition_response()  // Responde a definition
fn hover_response()       // Responde a hover
fn diagnostics_response() // Envia diagnósticos
```

---

## Referências

- [ LSP Specification](https://microsoft.github.io/language-server-protocol/)
- [VSCode LSP Sample](https://github.com/microsoft/vscode-extension-samples)
- [Neovim LSP Config](https://github.com/neovim/nvim-lspconfig)
- [Emacs lsp-mode](https://emacs-lsp.github.io/lsp-mode/)

---

*Documento criado em Fevereiro de 2026*
*AstraLang Compiler v0.1.0*
