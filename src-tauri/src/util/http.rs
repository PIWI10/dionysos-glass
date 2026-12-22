use std::{
  net::{IpAddr, SocketAddr},
  sync::Arc,
  time::Duration,
};

use reqwest::{
  Url,
  dns::{Addrs, Name, Resolve, Resolving},
  redirect,
};

// Per-IP connect timeout so reqwest's multi-IP fallback (hyper) engages
// instead of stalling on one dead anycast address. See reqwest#1939, reqwest#1940.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Dionysos Glass : ces clients téléchargent des adresses données par la page (thèmes, images,
/// plugins). Une page piégée s'en servait pour lire le réseau local : box, NAS, services de ce PC,
/// machines Tailscale. Seules les adresses publiques sont acceptées, redirections et DNS compris.
fn is_public(ip: IpAddr) -> bool {
  match ip {
    IpAddr::V4(v4) => {
      let [a, b, c, _] = v4.octets();
      !(v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_multicast()
        || a == 0
        || (a == 100 && (64..128).contains(&b)) // CGNAT, Tailscale
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (18..20).contains(&b))
        || a >= 240)
    }
    IpAddr::V6(v6) => {
      if let Some(v4) = v6.to_ipv4() {
        // ::ffff:a.b.c.d et ::a.b.c.d (dont ::1)
        return is_public(IpAddr::V4(v4));
      }
      let s = v6.segments();
      let embedded = |hi: u16, lo: u16| {
        let ([a, b], [c, d]) = (hi.to_be_bytes(), lo.to_be_bytes());
        is_public(IpAddr::from([a, b, c, d]))
      };
      match s[0] {
        0x64 if s[1] == 0xff9b => embedded(s[6], s[7]), // NAT64
        0x2002 => embedded(s[1], s[2]),                 // 6to4
        first => first & 0xe000 == 0x2000,              // seules adresses publiques : 2000::/3
      }
    }
  }
}

fn allowed(url: &Url) -> bool {
  match url.host_str() {
    // Une adresse écrite en chiffres ne passe pas par le DNS : contrôlée ici.
    Some(host) => host.trim_matches(['[', ']']).parse().map_or(true, is_public),
    None => false,
  }
}

struct PublicDns;

impl Resolve for PublicDns {
  fn resolve(&self, name: Name) -> Resolving {
    Box::pin(async move {
      let found = tauri::async_runtime::spawn_blocking(move || {
        std::net::ToSocketAddrs::to_socket_addrs(&(name.as_str(), 0)).map(Vec::from_iter)
      })
      .await??;
      let public: Vec<SocketAddr> = found.into_iter().filter(|a| is_public(a.ip())).collect();
      if public.is_empty() {
        return Err("this address is on a private network".into());
      }
      Ok(Box::new(public.into_iter()) as Addrs)
    })
  }
}

fn redirects() -> redirect::Policy {
  redirect::Policy::custom(|attempt| {
    if attempt.previous().len() > 10 {
      attempt.error("too many redirects")
    } else if !allowed(attempt.url()) {
      attempt.error("redirected to a private network")
    } else {
      attempt.follow()
    }
  })
}

/// GET d'une adresse fournie par la page ; `None` si elle vise le réseau local.
pub fn page_get(url: &str) -> Option<reqwest::RequestBuilder> {
  let url = Url::parse(url).ok().filter(allowed)?;
  let client = reqwest::Client::builder()
    .connect_timeout(CONNECT_TIMEOUT)
    .read_timeout(READ_TIMEOUT)
    .dns_resolver(Arc::new(PublicDns))
    .redirect(redirects())
    .build()
    .expect("failed to build reqwest client");
  Some(client.get(url))
}

/// Même chose pour les commandes synchrones (appelées hors du moteur asynchrone).
pub fn page_get_blocking(url: &str) -> Option<reqwest::blocking::RequestBuilder> {
  let url = Url::parse(url).ok().filter(allowed)?;
  let client = reqwest::blocking::Client::builder()
    .connect_timeout(CONNECT_TIMEOUT)
    .timeout(READ_TIMEOUT)
    .dns_resolver(Arc::new(PublicDns))
    .redirect(redirects())
    .build()
    .expect("failed to build reqwest blocking client");
  Some(client.get(url))
}

/// Client des mises à jour : HTTPS seulement, redirections comprises (sauf source de test).
pub fn update_client(https_only: bool) -> reqwest::Client {
  reqwest::Client::builder()
    .connect_timeout(CONNECT_TIMEOUT)
    .read_timeout(READ_TIMEOUT)
    .https_only(https_only)
    .build()
    .expect("failed to build reqwest client")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn local_networks_are_refused() {
    for url in [
      "http://127.0.0.1/",
      "http://127.1/",
      "http://2130706433/",
      "http://0x7f.1/",
      "http://0.0.0.0/",
      "http://10.0.0.1/",
      "http://172.20.1.1/",
      "http://192.168.1.1/",
      "http://169.254.169.254/latest/meta-data",
      "http://100.100.1.1/",
      "http://[::1]/",
      "http://[::ffff:192.168.1.1]/",
      "http://[fd7a:115c:a1e0::1]/",
      "http://[fe80::1]/",
      "http://[64:ff9b::c0a8:101]/",
      "http://[2002:c0a8:101::1]/",
      "file:///etc/passwd",
    ] {
      assert!(page_get(url).is_none(), "{url}");
    }
    for url in ["https://1.1.1.1/", "https://discord.com/app", "https://[2606:4700:4700::1111]/"] {
      assert!(page_get(url).is_some(), "{url}");
    }
  }

  #[test]
  fn names_that_point_home_are_refused() {
    let error = page_get_blocking("http://localhost:9/").unwrap().send().unwrap_err();
    assert!(format!("{error:?}").contains("private network"), "{error:?}");
  }
}
