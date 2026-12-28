//! В этой сборке VPN нет: обход блокировок настроен на роутере, колонка ходит напрямую.
//! Заглушка оставляет прежний интерфейс, чтобы не переписывать все подключения.

use crate::settings::Store;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Tunnel {
    pub socks: String,
    pub user: String,
    pub pass: String,
    pub udp: bool,
}

pub struct Proxy;

/// Куда ходить подключению. Туннель и блокировку теперь никто не выдаёт.
#[allow(dead_code)]
pub enum Route {
    Direct,
    Tunnel(Tunnel),
    Blocked(String),
}

impl Proxy {
    pub fn new(_store: Store) -> Arc<Proxy> {
        Arc::new(Proxy)
    }

    pub fn route(&self, _svc: &str) -> Route {
        Route::Direct
    }

    /// Ответ сервиса ядра «network» для плагина: {} — напрямую.
    pub fn network_reply(&self, _svc: &str) -> Value {
        json!({})
    }
}
