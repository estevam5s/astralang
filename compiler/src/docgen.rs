//! Gerador de documentação AstraLang
//!
//! Gera documentação em HTML/Markdown

use std::path::PathBuf;

/// Gera documentação para um arquivo
pub fn gerar_docs(arquivo: &PathBuf) -> Result<String, String> {
    let conteudo =
        std::fs::read_to_string(arquivo).map_err(|e| format!("Erro ao ler arquivo: {}", e))?;

    let mut doc = String::new();
    let nome = arquivo
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("módulo");

    // Header
    doc.push_str(&format!("# Módulo: {}\n\n", nome));

    // Parsear comentários de documentação
    let mut em_doc = false;
    let mut doc_atual = String::new();

    for linha in conteudo.lines() {
        if linha.starts_with("///") || linha.starts_with("//*") {
            em_doc = true;
            let texto = linha
                .trim_start_matches("///")
                .trim_start_matches("//*")
                .trim();
            doc_atual.push_str(texto);
            doc_atual.push('\n');
        } else if em_doc && !linha.trim().is_empty() {
            doc.push_str("## ");
            doc.push_str(&doc_atual);
            doc.push_str("\n\n");
            doc_atual.clear();
            em_doc = false;
        }
    }

    // Adicionar último bloco de documentação
    if !doc_atual.is_empty() {
        doc.push_str("## ");
        doc.push_str(&doc_atual);
    }

    Ok(doc)
}

/// Gera documentação completa do projeto
pub fn gerar_docs_projeto(dir: &PathBuf) -> Result<String, String> {
    let mut doc = String::new();

    doc.push_str("# Documentação do Projeto\n\n");
    doc.push_str("> Gerado por AstraLang\n\n");

    // Listar arquivos
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "astra") {
                if let Ok(file_doc) = gerar_docs(&path) {
                    doc.push_str(&file_doc);
                    doc.push_str("\n---\n\n");
                }
            }
        }
    }

    Ok(doc)
}
