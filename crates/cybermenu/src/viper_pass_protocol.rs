//! 单一整关通过请求的本地握手协议。禁止旧会话、重复编号和过期请求。
pub const MAX_LIFETIME_MS: u64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request { pub session: u128, pub id: u64, pub expires: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ready { pub session: u128, pub tick: u64, pub active: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptCode { Consumed, Accepted, NoActive, Error, Expired }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt { pub session: u128, pub id: u64, pub code: ReceiptCode }

pub fn session(text: &str) -> Option<u128> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "PM1" { return None; }
    let session = fields.next()?.parse().ok()?;
    (session != 0 && fields.next().is_none()).then_some(session)
}

fn fields(text: &str) -> Option<(u128, u64, &str)> {
    let mut fields = text.split_ascii_whitespace();
    if fields.next()? != "PM1" { return None; }
    let session = fields.next()?.parse().ok()?;
    let id = fields.next()?.parse().ok()?;
    let value = fields.next()?;
    (session != 0 && id != 0 && fields.next().is_none()).then_some((session, id, value))
}

impl Request {
    pub fn parse(text: &str) -> Option<Self> {
        let (session, id, expires) = fields(text)?;
        Some(Self { session, id, expires: expires.parse().ok()? })
    }
}
impl Ready {
    pub fn parse(text: &str) -> Option<Self> {
        let (session, tick, active) = fields(text)?;
        let active = match active { "0" => false, "1" => true, _ => return None };
        Some(Self { session, tick, active })
    }
}
impl Receipt {
    pub fn parse(text: &str) -> Option<Self> {
        let (session, id, code) = fields(text)?;
        let code = match code {
            "consumed" => ReceiptCode::Consumed,
            "accepted" => ReceiptCode::Accepted,
            "no_active" => ReceiptCode::NoActive,
            "error" => ReceiptCode::Error,
            "expired" => ReceiptCode::Expired,
            _ => return None,
        };
        Some(Self { session, id, code })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision { Ignore, Expired, Execute }

#[derive(Default)]
pub struct Gate { session: u128, last_id: u64 }
impl Gate {
    pub fn observe_session(&mut self, session: u128, existing: Option<Request>) {
        if self.session == session { return; }
        self.session = session;
        // 会话首次见到的请求一律视为历史记录，消费者从已发布就绪后的请求开始。
        self.last_id = existing.filter(|value| value.session == session).map_or(0, |value| value.id);
    }
    pub fn accept(&mut self, request: Request, now: u64) -> Decision {
        if request.session != self.session || request.id <= self.last_id { return Decision::Ignore; }
        self.last_id = request.id;
        if request.expires < now || request.expires > now.saturating_add(MAX_LIFETIME_MS) {
            Decision::Expired
        } else { Decision::Execute }
    }
}
