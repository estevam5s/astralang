# AstraLang - Documentação

Bem-vindo à documentação oficial da linguagem de programação AstraLang!

## 📚 Documentação Principal

| Documento | Descrição |
|-----------|------------|
| [Manual Completo](manual.md) | Referência completa da linguagem |
| [Guia de Instalação](instalacao.md) | Como instalar e configurar |
| [Referência Rápida](ReferenciaRapida.md) | Referência rápida de syntax |
| [Arquitetura](arquitetura.md) | Arquitetura do compilador |

## 🚀 Quick Start

### Hello World

```astra
fn main() {
    println("Hello, World!");
}
```

### Compilar e Executar

```bash
astrac build hello.astra
./hello
```

## 📖 Tutoriais

### Tutoriais Disponíveis

1. **Básico** - Primeiros passos na linguagem
2. **Intermediário** - Structs, enums, traits
3. **Avançado** - Concorrência, macros, native interop

## 📁 Estrutura da Documentação

```
doc/
├── README.md              # Este arquivo
├── manual.md             # Manual completo
├── instalacao.md         # Guia de instalação
├── ReferenciaRapida.md   # Referência rápida
└── arquitetura.md        # Arquitetura do compilador
```

## 🔗 Links Úteis

- [Repositório GitHub](https://github.com/astralang/astralang)
- [Forum](https://forum.astralang.io)
- [Discord](https://discord.gg/astralang)

## 📝 Exemplos

Veja a pasta `examples/` para exemplos completos:

```
examples/
├── fundamentals/     # Exemplos básicos
├── data_structures/ # Estruturas de dados
├── oop/            # Orientação a objetos
├── functional/     # Programação funcional
├── concurrency/   # Concorrência
└── design_patterns/ # Padrões de projeto
```

## 🛠️ Ferramentas

| Ferramenta | Descrição |
|------------|-----------|
| `astrac` | Compilador CLI |
| `apm` | Gerenciador de pacotes |
| `astrac fmt` | Formatador de código |
| `astrac doc` | Gerador de documentação |
| `astrac test` | Executor de testes |

## 📋 Roadmap

- [x] Core language
- [x] Sistema de tipos
- [x] Ownership/Borrowing
- [x] Geração de código LLVM
- [ ] Stdlib completa
- [ ] Package manager
- [ ] IDE plugins

## Licença

MIT License - feel free to use!
