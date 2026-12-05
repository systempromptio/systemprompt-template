//! The in-memory store's mobile sign-in, with the Postgres store's rules.

#![expect(
    clippy::significant_drop_tightening,
    reason = "each method is one critical section over the store, as a transaction is in Postgres"
)]

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;
use systemprompt_relay::credential::CredentialHash;
use systemprompt_relay::ids::{MobileGrantId, PeerKind, RelayDeviceId};
use systemprompt_relay::store::{
    CodeRedemption, DecisionOutcome, DeviceRecord, GrantDecision, GrantOutcome, MobileAuthStore,
    NewGrant, RedeemOutcome, RelayStoreError,
};
use systemprompt_relay_entry::accounts::{MobileAccount, RelayAccounts, RelayAccountsError};

use crate::remote::relay_store::{Mem, MemoryStore};

#[derive(Debug, Clone)]
pub(crate) struct Grant {
    id: MobileGrantId,
    user: UserId,
    request: CredentialHash,
    code: Option<CredentialHash>,
    challenge: String,
    state: String,
    device_name: String,
    expires_at: DateTime<Utc>,
    decided: bool,
    redeemed: bool,
    device: Option<RelayDeviceId>,
}

fn account(mem: &Mem, user: &UserId) -> Option<MobileAccount> {
    (mem.users.contains(user) && !mem.inactive.contains(user)).then(|| MobileAccount {
        user: user.clone(),
        name: user.to_string(),
        email: format!("{user}@example.test"),
        roles: vec!["user".to_owned()],
    })
}

fn revoke(mem: &mut Mem, device: RelayDeviceId, now: DateTime<Utc>) -> bool {
    mem.devices
        .iter_mut()
        .find(|(record, _)| record.id == device && record.revoked_at.is_none())
        .map(|(record, _)| record.revoked_at = Some(now))
        .is_some()
}

fn sign_in(mem: &mut Mem, grant: &Grant, redemption: &CodeRedemption) -> RedeemOutcome {
    let existing = mem
        .live(&grant.user)
        .find(|device| device.peer == redemption.peer)
        .cloned();
    let replaced = match existing {
        Some(device) if device.kind == PeerKind::Desktop => return RedeemOutcome::PeerTaken,
        other => other.map(|device| device.id),
    };
    let live = mem.live(&grant.user).count() - usize::from(replaced.is_some());
    if live >= redemption.max_devices as usize {
        return RedeemOutcome::DeviceLimit;
    }
    if let Some(previous) = replaced {
        revoke(mem, previous, redemption.now);
    }
    let device = DeviceRecord {
        id: redemption.device,
        user: grant.user.clone(),
        kind: PeerKind::Phone,
        peer: redemption.peer,
        name: grant.device_name.clone(),
        created_at: redemption.now,
        last_seen_at: Some(redemption.now),
        revoked_at: None,
    };
    mem.devices
        .push((device.clone(), Some(redemption.credential.clone())));
    if let Some(row) = mem.grants.iter_mut().find(|row| row.id == grant.id) {
        row.device = Some(redemption.device);
    }
    RedeemOutcome::SignedIn { device, replaced }
}

#[async_trait]
impl RelayAccounts for MemoryStore {
    async fn find_person(
        &self,
        user: &UserId,
    ) -> Result<Option<MobileAccount>, RelayAccountsError> {
        Ok(account(&self.mem.lock().unwrap(), user))
    }
}

#[async_trait]
impl MobileAuthStore for MemoryStore {
    async fn insert_grant(&self, grant: &NewGrant) -> Result<GrantOutcome, RelayStoreError> {
        let mut mem = self.mem.lock().unwrap();
        let open = mem
            .grants
            .iter()
            .filter(|row| row.user == grant.user && !row.decided && row.expires_at > grant.now)
            .count();
        if open >= grant.max_open as usize {
            return Ok(GrantOutcome::TooMany);
        }
        mem.grants.push(Grant {
            id: grant.id,
            user: grant.user.clone(),
            request: grant.request.clone(),
            code: None,
            challenge: grant.challenge.clone(),
            state: grant.state.clone(),
            device_name: grant.device_name.clone(),
            expires_at: grant.expires_at,
            decided: false,
            redeemed: false,
            device: None,
        });
        Ok(GrantOutcome::Inserted)
    }

    async fn decide_grant(
        &self,
        decision: &GrantDecision,
    ) -> Result<DecisionOutcome, RelayStoreError> {
        let mut mem = self.mem.lock().unwrap();
        let Some(grant) = mem
            .grants
            .iter_mut()
            .find(|row| row.request == decision.request && row.user == decision.user)
        else {
            return Ok(DecisionOutcome::Unknown);
        };
        if grant.decided {
            return Ok(DecisionOutcome::Decided);
        }
        if grant.expires_at <= decision.now {
            return Ok(DecisionOutcome::Expired);
        }
        grant.decided = true;
        Ok(match &decision.code {
            Some((code, expires_at)) => {
                grant.code = Some(code.clone());
                grant.expires_at = *expires_at;
                DecisionOutcome::Approved {
                    state: grant.state.clone(),
                }
            },
            None => DecisionOutcome::Denied {
                state: grant.state.clone(),
            },
        })
    }

    async fn redeem_code(
        &self,
        redemption: &CodeRedemption,
    ) -> Result<RedeemOutcome, RelayStoreError> {
        let mut mem = self.mem.lock().unwrap();
        let Some(grant) = mem
            .grants
            .iter()
            .find(|row| row.code.as_ref() == Some(&redemption.code))
            .cloned()
        else {
            return Ok(RedeemOutcome::Unknown);
        };
        if grant.redeemed {
            let revoked = grant
                .device
                .filter(|device| revoke(&mut mem, *device, redemption.now));
            return Ok(RedeemOutcome::Used {
                user: grant.user,
                revoked,
            });
        }
        if let Some(row) = mem.grants.iter_mut().find(|row| row.id == grant.id) {
            row.redeemed = true;
        }
        Ok(if grant.expires_at <= redemption.now {
            RedeemOutcome::Expired
        } else if grant.challenge != redemption.challenge {
            RedeemOutcome::Mismatch
        } else {
            sign_in(&mut mem, &grant, redemption)
        })
    }

    async fn delete_expired_grants(&self, before: DateTime<Utc>) -> Result<u64, RelayStoreError> {
        let mut mem = self.mem.lock().unwrap();
        let start = mem.grants.len();
        mem.grants.retain(|row| row.expires_at >= before);
        Ok((start - mem.grants.len()) as u64)
    }
}
