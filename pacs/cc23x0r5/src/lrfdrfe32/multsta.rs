#[doc = "Register `MULTSTA` reader"]
pub type R = crate::R<MultstaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Busy = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Idle = 0,
}
impl From<Stat> for bool {
    #[inline(always)]
    fn from(variant: Stat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STAT` reader - Internal. Only to be used through TI provided API."]
pub type StatR = crate::BitReader<Stat>;
impl StatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stat {
        match self.bits {
            true => Stat::Busy,
            false => Stat::Idle,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == Stat::Busy
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Stat::Idle
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stat(&self) -> StatR {
        StatR::new((self.bits & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`multsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MultstaSpec;
impl crate::RegisterSpec for MultstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`multsta::R`](R) reader structure"]
impl crate::Readable for MultstaSpec {}
#[doc = "`reset()` method sets MULTSTA to value 0"]
impl crate::Resettable for MultstaSpec {
    const RESET_VALUE: u32 = 0;
}
