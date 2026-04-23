use crate::coverage_gaps_builder::*;
use anyhow::Context as _;
pub struct Cli<T: CliConfig> {
    client: Client,
    config: T,
}

impl<T: CliConfig> Cli<T> {
    pub fn new(client: Client, config: T) -> Self {
        Self { client, config }
    }

    pub fn get_command(cmd: CliCommand) -> ::clap::Command {
        match cmd {
            CliCommand::GetAnimal => Self::cli_get_animal(),
            CliCommand::GetFreeformMap => Self::cli_get_freeform_map(),
            CliCommand::GetStringMap => Self::cli_get_string_map(),
            CliCommand::GetStringOrInt => Self::cli_get_string_or_int(),
        }
    }

    pub fn cli_get_animal() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub fn cli_get_freeform_map() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub fn cli_get_string_map() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub fn cli_get_string_or_int() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub async fn execute(
        &self,
        cmd: CliCommand,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        match cmd {
            CliCommand::GetAnimal => self.execute_get_animal(matches).await,
            CliCommand::GetFreeformMap => self.execute_get_freeform_map(matches).await,
            CliCommand::GetStringMap => self.execute_get_string_map(matches).await,
            CliCommand::GetStringOrInt => self.execute_get_string_or_int(matches).await,
        }
    }

    pub async fn execute_get_animal(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_animal();
        self.config.execute_get_animal(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_freeform_map(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_freeform_map();
        self.config
            .execute_get_freeform_map(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_string_map(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_string_map();
        self.config.execute_get_string_map(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_string_or_int(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_string_or_int();
        self.config
            .execute_get_string_or_int(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }
}

pub trait CliConfig {
    fn success_item<T>(&self, value: &ResponseValue<T>)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn success_no_item(&self, value: &ResponseValue<()>);
    fn error<T>(&self, value: &Error<T>)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_start<T>(&self)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_item<T>(&self, value: &T)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_end_success<T>(&self)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_end_error<T>(&self, value: &Error<T>)
    where
        T: std::clone::Clone + schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn execute_get_animal(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetAnimal,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_freeform_map(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetFreeformMap,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_string_map(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetStringMap,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_string_or_int(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetStringOrInt,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Copy, Clone, Debug)]
pub enum CliCommand {
    GetAnimal,
    GetFreeformMap,
    GetStringMap,
    GetStringOrInt,
}

impl CliCommand {
    pub fn iter() -> impl Iterator<Item = CliCommand> {
        vec![
            CliCommand::GetAnimal,
            CliCommand::GetFreeformMap,
            CliCommand::GetStringMap,
            CliCommand::GetStringOrInt,
        ]
        .into_iter()
    }

    pub fn operation_id(&self) -> &'static str {
        match self {
            CliCommand::GetAnimal => "get_animal",
            CliCommand::GetFreeformMap => "get_freeform_map",
            CliCommand::GetStringMap => "get_string_map",
            CliCommand::GetStringOrInt => "get_string_or_int",
        }
    }
}
