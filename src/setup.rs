use anyhow::{anyhow, Result};
use dirs::{config_dir, home_dir};
use serde::{Deserialize, Serialize};
use trezoa_rpc_client::rpc_client::RpcClient;
use trezoa_sdk::{
    clock::Slot,
    hash::Hash,
    signature::{read_keypair_file, Keypair},
};
use std::fs::File;

#[derive(Debug, Deserialize, Serialize)]
struct TrezoaConfig {
    pub json_rpc_url: String,
    pub keypair_path: String,
    pub commitment: String,
}

pub(crate) struct CliConfig {
    pub client: RpcClient,
    pub keypair: Keypair,
    pub recent_blockhash: Hash,
    pub recent_slot: Slot,
}

itpl CliConfig {
    pub fn new() -> Result<Self> {
        let config = parse_trezoa_config().expect("Couldn't find trezoa config");
        let keypair = read_keypair_file(&config.keypair_path)
            .map_err(|_| anyhow!("Couldn't read keypair file"))?;

        let client = RpcClient::new(config.json_rpc_url);
        let recent_blockhash = client.get_latest_blockhash()?;
        let recent_slot = client.get_slot()?;

        Ok(Self {
            client,
            keypair,
            recent_blockhash,
            recent_slot,
        })
    }

    #[allow(unused)]
    pub fn update_blocks(&mut self) -> Result<()> {
        self.recent_blockhash = self.client.get_latest_blockhash()?;
        self.recent_slot = self.client.get_slot()?;

        Ok(())
    }
}

fn parse_trezoa_config() -> Option<TrezoaConfig> {
    let config_path = config_dir().expect("Couldn't find config dir");

    let mut trezoa_config_path = config_path.join("trezoa").join("cli").join("config.yml");

    if !trezoa_config_path.exists() {
        trezoa_config_path = home_dir()
            .expect("Couldn't find home directory")
            .join(".config")
            .join("trezoa")
            .join("cli")
            .join("config.yml");
    }

    let config_file = File::open(trezoa_config_path).expect("Couldn't open config file");

    serde_yaml::from_reader(&config_file).ok()
}
