# 1️⃣4️⃣ Arquitetura de Software

## 📌 Clean Architecture

```
src/
├── domain/           # Entidades de negócio
├── application/     # Casos de uso
├── infrastructure/  # Implementações externas
└── presentation/    # Interface adapters
```

### Exemplo

```astra
entity Usuario {
    id: i32,
    nome: str,
    email: str,
}

fn cadastrar_usuario(repositorio: &RepositorioUsuario, 
                     nome: str, email: str) -> Result<Usuario, str> {
    let usuario = Usuario::new(nome, email);
    repositorio.salvar(usuario)
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
