use std::{
    fs::OpenOptions,
    io::{Seek, SeekFrom},
    path::PathBuf,
};

use clap::Parser;
use color_eyre::eyre;
use inquire::{
    Confirm, CustomUserError, Editor, Text,
    validator::{StringValidator, Validation},
};

use crate::form::{AutoEntry, Form, FormEntry};

mod form;

#[derive(Parser)]
struct Cli {
    /// The path to the form file
    ///
    /// Supported formats are toml and yaml resolved by extension with a fallback on toml
    pub form: PathBuf,
}

fn main() -> eyre::Result<()> {
    let args = Cli::parse();

    let config = std::fs::read_to_string(&args.form)?;

    let config: Form = match args.form.extension().and_then(|s| s.to_str()) {
        Some("yaml" | "yml") => serde_yaml::from_str(&config)?,
        None | Some("toml") => toml::from_str(&config)?,
        Some(other) => {
            eyre::bail!("{other} extension is not supported")
        }
    };

    let mut data = vec![];
    let mut idx = 0;
    loop {
        let entry = &config.entries[idx];

        let prompt_output = match entry {
            FormEntry::Auto(auto_entry) => match auto_entry {
                AutoEntry::Now => Some(chrono::Local::now().to_rfc3339()),
            },
            FormEntry::Text(text_entry) => {
                if text_entry.editor {
                    let mut editor_prompt = Editor::new(&text_entry.prompt);

                    if let Some(help_message) = &text_entry.help_message {
                        editor_prompt = editor_prompt.with_help_message(help_message);
                    }

                    if let Some(default_value) = &text_entry.default_value {
                        editor_prompt = editor_prompt.with_predefined_text(default_value);
                    }

                    editor_prompt.prompt_skippable()?
                } else {
                    let mut text_prompt = Text::new(&text_entry.prompt);

                    if let Some(help_message) = &text_entry.help_message {
                        text_prompt = text_prompt.with_help_message(help_message);
                    }

                    if let Some(default_value) = &text_entry.default_value {
                        text_prompt = text_prompt.with_default(default_value);
                    }

                    text_prompt.prompt_skippable()?
                }
            }
            FormEntry::Rating(rating_entry) => {
                let mut text_prompt = Text::new(&rating_entry.prompt)
                    .with_validator(validate_rating(rating_entry.max_value));

                if let Some(help_message) = &rating_entry.help_message {
                    text_prompt = text_prompt.with_help_message(help_message);
                }

                text_prompt.prompt_skippable()?
            }
            FormEntry::Num(num_entry) => {
                let mut text_prompt = Text::new(&num_entry.prompt)
                    .with_validator(validate_num(num_entry.min, num_entry.max));

                if let Some(help_message) = &num_entry.help_message {
                    text_prompt = text_prompt.with_help_message(help_message);
                }

                let v = text_prompt.prompt_skippable()?;

                v.map(|s| s.parse::<f64>())
                    .transpose()?
                    .map(|n| {
                        let precision = num_entry.precision.unwrap_or(2);
                        let power_of_10 = 10.0f64.powi(precision as i32);
                        (n * power_of_10).round() / power_of_10
                    })
                    .map(|n| n.to_string())
            }
            FormEntry::Confirm(confirm_entry) => {
                let mut confirm_prompt =
                    Confirm::new(&confirm_entry.prompt).with_default(confirm_entry.default);

                if let Some(help_message) = &confirm_entry.help_message {
                    confirm_prompt = confirm_prompt.with_help_message(help_message);
                }

                confirm_prompt.prompt_skippable()?.map(|b| b.to_string())
            }
        };

        if let Some(output) = prompt_output {
            data.insert(idx, output);
            idx += 1;
        } else {
            println!("Form cancelled");
            return Ok(());
        }

        if idx >= config.entries.len() {
            break;
        }
    }

    let Some(target) = config.target else {
        return Ok(());
    };

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut f = OpenOptions::new()
        .write(true)
        .truncate(false)
        .create(true)
        .open(target)?;

    f.seek(SeekFrom::End(0))?;

    let mut writer = csv::Writer::from_writer(f);
    writer.write_record(data)?;
    writer.flush()?;

    Ok(())
}

fn validate_rating(max: usize) -> impl StringValidator {
    move |s: &str| -> Result<Validation, CustomUserError> {
        match s.parse::<usize>() {
            Ok(n) if n > max => Ok(Validation::Invalid(
                format!("The rating should be below {max}").into(),
            )),
            Ok(_) => Ok(Validation::Valid),
            Err(error) => Ok(Validation::Invalid(
                format!("The rating should be a valid number: {error}").into(),
            )),
        }
    }
}

fn validate_num(min: Option<f64>, max: Option<f64>) -> impl StringValidator {
    move |s: &str| -> Result<Validation, CustomUserError> {
        let n = match s.parse::<f64>() {
            Ok(n) => n,
            Err(error) => {
                return Ok(Validation::Invalid(
                    format!("Invalid value: {error}").into(),
                ));
            }
        };

        if let Some(min) = min
            && n < min
        {
            return Ok(Validation::Invalid(
                format!("{n} is below the min value {min}").into(),
            ));
        }

        if let Some(max) = max
            && n > max
        {
            return Ok(Validation::Invalid(
                format!("{n} is above the max value {max}").into(),
            ));
        }

        Ok(Validation::Valid)
    }
}
