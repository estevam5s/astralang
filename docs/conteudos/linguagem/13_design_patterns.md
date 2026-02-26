# 1️⃣3️⃣ Design Patterns

## 📌 Singleton

```astra
entity Configuracao {
    static instancia: Configuracao,
    
    pub static fn get_instance() -> &Configuracao {
        if instancia == null {
            instancia = Configuracao::new();
        }
        instancia
    }
}
```

## 📌 Factory

```astra
contract Forma {
    fn area(&self) -> f64;
}

entity FormaFactory {
    pub fn criar(tipo: str) -> Forma {
        match tipo {
            "circulo" => Circulo { raio: 1.0 },
            "quadrado" => Quadrado { lado: 1.0 },
            _ => throw "Tipo inválido",
        }
    }
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
