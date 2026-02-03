use std::process::Command;

pub struct SvnBackend {
    current_path: String,
}

impl SvnBackend {
    pub fn new() -> Self {
        SvnBackend {
            current_path: String::from("."),
        }
    }

    pub fn execute_command(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new("svn")
            .args(args)
            .current_dir(&self.current_path)
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                
                if output.status.success() {
                    Ok(if stdout.is_empty() { 
                        "Comando executado com sucesso!".to_string() 
                    } else { 
                        stdout 
                    })
                } else {
                    Err(if stderr.is_empty() { 
                        "Erro ao executar comando SVN".to_string() 
                    } else { 
                        stderr 
                    })
                }
            }
            Err(e) => Err(format!(
                "Erro ao executar comando SVN: {}\nCertifique-se de que o SVN está instalado.",
                e
            )),
        }
    }

    pub fn status(&self) -> Result<String, String> {
        self.execute_command(&["status"])
    }

    pub fn update(&self) -> Result<String, String> {
        self.execute_command(&["update"])
    }

    pub fn commit(&self, message: &str) -> Result<String, String> {
        if message.is_empty() {
            return Err("Mensagem de commit não pode estar vazia".to_string());
        }
        self.execute_command(&["commit", "-m", message])
    }

    pub fn add(&self, file: &str) -> Result<String, String> {
        if file.is_empty() {
            return Err("Nome do arquivo não pode estar vazio".to_string());
        }
        self.execute_command(&["add", file])
    }

    pub fn diff(&self) -> Result<String, String> {
        self.execute_command(&["diff"])
    }

    pub fn log(&self) -> Result<String, String> {
        self.execute_command(&["log", "-l", "10"])
    }

    pub fn info(&self) -> Result<String, String> {
        self.execute_command(&["info"])
    }

    pub fn checkout(&self, url: &str, path: &str) -> Result<String, String> {
        if url.is_empty() {
            return Err("URL do repositório não pode estar vazia".to_string());
        }
        
        if path.is_empty() {
            self.execute_command(&["checkout", url])
        } else {
            self.execute_command(&["checkout", url, path])
        }
    }

    pub fn set_current_path(&mut self, path: String) {
        self.current_path = path;
    }

    pub fn get_current_path(&self) -> &str {
        &self.current_path
    }
}
