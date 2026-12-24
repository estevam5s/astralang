# 1️⃣2️⃣ SOLID

## 📌 Single Responsibility

```astra
entity GravadorArquivo {
    pub fn salvar(&self, dados: str) { }
}

entity CalculadoraEstatisticas {
    pub fn calcular_media(&self, numeros: [f64]) -> f64 { 0.0 }
}

entity EnviadorEmail {
    pub fn enviar(&self, destinatario: str, mensagem: str) { }
}
```

## 📌 Open/Closed

```astra
entity Figura {
    pub fn area(&self) -> f64 { 0.0 }
}

entity Circulo extends Figura {
    raio: f64,
    pub fn area(&self) -> f64 { 3.14 * self.raio * self.raio }
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
