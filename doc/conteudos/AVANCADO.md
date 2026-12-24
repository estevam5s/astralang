# 1️⃣5️⃣ Conceitos Avançados

## 📌 Domain-Driven Design (DDD)

```astra
entity Pedido {
    id: PedidoId,
    cliente: Cliente,
    itens: [ItemPedido],
    status: StatusPedido,
    
    pub fn adicionar_item(&mut self, item: ItemPedido) {
        self.itens.push(item);
    }
    
    pub fn calcular_total(&self) -> f64 {
        self.itens.iter().map(|i| i.preco * i.quantidade).sum()
    }
}
```

## 📌 CQRS

```astra
command CriarPedido {
    cliente_id: i32,
    itens: [ItemDTO],
}

commandHandler CriarPedidoHandler {
    pub fn executar(cmd: CriarPedido) -> Result<i32, str> {
        // Lógica de criação
    }
}
```

## 📌 Event Sourcing

```astra
entity Evento {
    tipo: str,
    dados: str,
    timestamp: i64,
}

entity EventStore {
    eventos: [Evento],
    
    pub fn append(&mut self, evento: Evento) {
        self.eventos.push(evento);
    }
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
