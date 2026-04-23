#[doc = "Register `TDCSTAT` reader"]
pub type R = crate::R<TdcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 6"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    #[doc = "46: Internal. Only to be used through TI provided API."]
    ForceStop = 46,
    #[doc = "30: Internal. Only to be used through TI provided API."]
    StartFall = 30,
    #[doc = "22: Internal. Only to be used through TI provided API."]
    WaitClrCntDone = 22,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Por = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    GetResult = 14,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    WaitStopCntdwn = 12,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    WaitStop = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    ClrCnt = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Idle = 6,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    WaitStartStopCntEn = 4,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    WaitStart = 0,
}
impl From<State> for u8 {
    #[inline(always)]
    fn from(variant: State) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for State {
    type Ux = u8;
}
impl crate::IsEnum for State {}
#[doc = "Field `STATE` reader - Internal. Only to be used through TI provided API."]
pub type StateR = crate::FieldReader<State>;
impl StateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<State> {
        match self.bits {
            46 => Some(State::ForceStop),
            30 => Some(State::StartFall),
            22 => Some(State::WaitClrCntDone),
            15 => Some(State::Por),
            14 => Some(State::GetResult),
            12 => Some(State::WaitStopCntdwn),
            8 => Some(State::WaitStop),
            7 => Some(State::ClrCnt),
            6 => Some(State::Idle),
            4 => Some(State::WaitStartStopCntEn),
            0 => Some(State::WaitStart),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_force_stop(&self) -> bool {
        *self == State::ForceStop
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_start_fall(&self) -> bool {
        *self == State::StartFall
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_wait_clr_cnt_done(&self) -> bool {
        *self == State::WaitClrCntDone
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_por(&self) -> bool {
        *self == State::Por
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_get_result(&self) -> bool {
        *self == State::GetResult
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_wait_stop_cntdwn(&self) -> bool {
        *self == State::WaitStopCntdwn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_wait_stop(&self) -> bool {
        *self == State::WaitStop
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clr_cnt(&self) -> bool {
        *self == State::ClrCnt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == State::Idle
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_wait_start_stop_cnt_en(&self) -> bool {
        *self == State::WaitStartStopCntEn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_wait_start(&self) -> bool {
        *self == State::WaitStart
    }
}
#[doc = "Field `DONE` reader - Internal. Only to be used through TI provided API."]
pub type DoneR = crate::BitReader;
#[doc = "Field `SAT` reader - Internal. Only to be used through TI provided API."]
pub type SatR = crate::BitReader;
#[doc = "Field `START_BF` reader - Internal. Only to be used through TI provided API."]
pub type StartBfR = crate::BitReader;
#[doc = "Field `STOP_BF` reader - Internal. Only to be used through TI provided API."]
pub type StopBfR = crate::BitReader;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn done(&self) -> DoneR {
        DoneR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sat(&self) -> SatR {
        SatR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start_bf(&self) -> StartBfR {
        StartBfR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stop_bf(&self) -> StopBfR {
        StopBfR::new(((self.bits >> 9) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcstatSpec;
impl crate::RegisterSpec for TdcstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcstat::R`](R) reader structure"]
impl crate::Readable for TdcstatSpec {}
#[doc = "`reset()` method sets TDCSTAT to value 0x06"]
impl crate::Resettable for TdcstatSpec {
    const RESET_VALUE: u32 = 0x06;
}
