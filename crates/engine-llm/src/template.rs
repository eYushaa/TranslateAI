//! Modelin kendi sohbet şablonunu (Jinja) işler. llama.cpp'nin yerleşik listesi yeni modelleri
//! (ör. Gemma 4) tanımadığı için şablon doğrudan çalıştırılır.

use minijinja::{context, Environment, Error, ErrorKind};

pub fn render(tmpl: Option<&str>, system: &str, user: &str, bos: &str, eos: &str) -> String {
    if let Some(src) = tmpl {
        if let Ok(out) = render_jinja(src, &[("system", system), ("user", user)], bos, eos) {
            // Bazı şablonlar sistem mesajını hata vermeden yutar.
            if out.contains(user.trim()) && out.contains(system.trim()) {
                return out;
            }
        }
        let merged = format!("{system}\n\n{user}");
        if let Ok(out) = render_jinja(src, &[("user", &merged)], bos, eos) {
            return out;
        }
    }
    format!("<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n")
}

fn render_jinja(src: &str, messages: &[(&str, &str)], bos: &str, eos: &str) -> Result<String, Error> {
    let mut env = Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
    env.add_function("raise_exception", |msg: String| -> Result<String, Error> { Err(Error::new(ErrorKind::InvalidOperation, msg)) });
    env.add_function("strftime_now", |_: String| String::new());
    env.add_template("chat", src)?;
    let messages: Vec<_> = messages.iter().map(|(role, content)| context! { role, content }).collect();
    env.get_template("chat")?.render(context! {
        messages,
        add_generation_prompt => true,
        // Çeviride akıl yürütme yalnızca gecikme ekler.
        enable_thinking => false,
        bos_token => bos,
        eos_token => eos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEMMA_LIKE: &str = "{{ bos_token }}{% for m in messages %}{{ '<|turn>' + m['role'] + '\n' }}{{ m.content.strip() }}{{ '<turn|>\n' }}{% endfor %}{% if add_generation_prompt %}{{ '<|turn>model\n' }}{% endif %}";

    #[test]
    fn renders_model_template() {
        let out = render(Some(GEMMA_LIKE), "SYS", "Merhaba", "<bos>", "<eos>");
        assert_eq!(out, "<bos><|turn>system\nSYS<turn|>\n<|turn>user\nMerhaba<turn|>\n<|turn>model\n");
    }

    #[test]
    fn merges_system_when_template_rejects_it() {
        let t = "{% for m in messages %}{% if m.role == 'system' %}{{ raise_exception('no system') }}{% endif %}[{{ m.content }}]{% endfor %}";
        assert_eq!(render(Some(t), "SYS", "U", "", ""), "[SYS\n\nU]");
    }

    #[test]
    fn falls_back_to_chatml() {
        assert!(render(None, "S", "U", "", "").ends_with("<|im_start|>assistant\n"));
    }
}
