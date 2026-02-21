//! Formatador de código AstraLang
//!
//! Implementa formatação automática de código

use std::path::PathBuf;

/// Formata o código fonte
pub fn formatar(arquivo: &PathBuf) -> Result<String, String> {
    let conteudo =
        std::fs::read_to_string(arquivo).map_err(|e| format!("Erro ao ler arquivo: {}", e))?;

    let mut formatado = String::new();
    let mut indentacao = 0;
    let mut linha = String::new();
    let mut em_string = false;
    let mut char_anterior = ' ';

    for ch in conteudo.chars() {
        // Tratamento de strings
        if ch == '"' && char_anterior != '\\' {
            em_string = !em_string;
            linha.push(ch);
        } else if em_string {
            linha.push(ch);
        } else {
            // Controle de indentação
            match ch {
                '{' => {
                    linha.push(ch);
                    formatado.push_str(&linha);
                    formatado.push('\n');
                    indentacao += 1;
                    linha = "    ".repeat(indentacao);
                }
                '}' => {
                    indentacao = indentacao.saturating_sub(1);
                    if !linha.trim().is_empty() {
                        formatado.push_str(&linha);
                    }
                    linha = "    ".repeat(indentacao);
                    linha.push(ch);
                    formatado.push_str(&linha);
                    formatado.push('\n');
                    linha = "    ".repeat(indentacao);
                }
                '\n' => {
                    let trimmed = linha.trim();
                    if !trimmed.is_empty() {
                        formatado.push_str(trimmed);
                        formatado.push('\n');
                    }
                    linha = "    ".repeat(indentacao);
                }
                _ => {
                    linha.push(ch);
                }
            }
        }
        char_anterior = ch;
    }

    // Adicionar última linha se não estiver vazia
    let trimmed = linha.trim();
    if !trimmed.is_empty() {
        formatado.push_str(trimmed);
        formatado.push('\n');
    }

    Ok(formatado)
}

/// Verifica se o código precisa de formatação
pub fn verificar(arquivo: &PathBuf) -> Result<bool, String> {
    let original =
        std::fs::read_to_string(arquivo).map_err(|e| format!("Erro ao ler arquivo: {}", e))?;

    let formatado = formatar(arquivo)?;

    Ok(original != formatado)
}
