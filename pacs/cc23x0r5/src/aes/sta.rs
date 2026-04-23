#[doc = "Register `STA` reader"]
pub type R = crate::R<StaSpec>;
#[doc = "State Field gives the state of the AES engine.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    #[doc = "1: AES operation active"]
    Busy = 1,
    #[doc = "0: AES engine is IDLE"]
    Idle = 0,
}
impl From<State> for bool {
    #[inline(always)]
    fn from(variant: State) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STATE` reader - State Field gives the state of the AES engine."]
pub type StateR = crate::BitReader<State>;
impl StateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> State {
        match self.bits {
            true => State::Busy,
            false => State::Idle,
        }
    }
    #[doc = "AES operation active"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == State::Busy
    }
    #[doc = "AES engine is IDLE"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == State::Idle
    }
}
#[doc = "BUF Status Field gives the status of BUF, indicating EMPTY or FULL, when AUTOCFG.TRGAES = WRBUF3. If AUTOCFG.TRGAES != WRBUF3, then STA.BUFSTA will hold the value 0. Note : Useful for CBC-MAC\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bufsta {
    #[doc = "1: Data stored in BUF is not yet consumed by the AES engine. Next block of data cannot be written into BUF until STA.STATE = IDLE."]
    Full = 1,
    #[doc = "0: Data stored in BUF is already consumed by the AES engine and next block of data can be written in BUF."]
    Empty = 0,
}
impl From<Bufsta> for bool {
    #[inline(always)]
    fn from(variant: Bufsta) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUFSTA` reader - BUF Status Field gives the status of BUF, indicating EMPTY or FULL, when AUTOCFG.TRGAES = WRBUF3. If AUTOCFG.TRGAES != WRBUF3, then STA.BUFSTA will hold the value 0. Note : Useful for CBC-MAC"]
pub type BufstaR = crate::BitReader<Bufsta>;
impl BufstaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bufsta {
        match self.bits {
            true => Bufsta::Full,
            false => Bufsta::Empty,
        }
    }
    #[doc = "Data stored in BUF is not yet consumed by the AES engine. Next block of data cannot be written into BUF until STA.STATE = IDLE."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Bufsta::Full
    }
    #[doc = "Data stored in BUF is already consumed by the AES engine and next block of data can be written in BUF."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == Bufsta::Empty
    }
}
impl R {
    #[doc = "Bit 0 - State Field gives the state of the AES engine."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - BUF Status Field gives the status of BUF, indicating EMPTY or FULL, when AUTOCFG.TRGAES = WRBUF3. If AUTOCFG.TRGAES != WRBUF3, then STA.BUFSTA will hold the value 0. Note : Useful for CBC-MAC"]
    #[inline(always)]
    pub fn bufsta(&self) -> BufstaR {
        BufstaR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "Status This register provides information on AES accellerator state and BUF status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StaSpec;
impl crate::RegisterSpec for StaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sta::R`](R) reader structure"]
impl crate::Readable for StaSpec {}
#[doc = "`reset()` method sets STA to value 0"]
impl crate::Resettable for StaSpec {
    const RESET_VALUE: u32 = 0;
}
