#[doc = "Register `HFXTSTAT` reader"]
pub type R = crate::R<HfxtstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Qual = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nonqual = 0,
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
            true => Stat::Qual,
            false => Stat::Nonqual,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_qual(&self) -> bool {
        *self == Stat::Qual
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nonqual(&self) -> bool {
        *self == Stat::Nonqual
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stat(&self) -> StatR {
        StatR::new((self.bits & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfxtstatSpec;
impl crate::RegisterSpec for HfxtstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfxtstat::R`](R) reader structure"]
impl crate::Readable for HfxtstatSpec {}
#[doc = "`reset()` method sets HFXTSTAT to value 0"]
impl crate::Resettable for HfxtstatSpec {
    const RESET_VALUE: u32 = 0;
}
