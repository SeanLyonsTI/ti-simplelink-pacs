#[doc = "Register `VREFSTA` reader"]
pub type R = crate::R<VrefstaSpec>;
#[doc = "VREF settling / good status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Good {
    #[doc = "1: VREF voltage is good."]
    Ok = 1,
    #[doc = "0: VREF voltage is not good."]
    NotOk = 0,
}
impl From<Good> for bool {
    #[inline(always)]
    fn from(variant: Good) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GOOD` reader - VREF settling / good status."]
pub type GoodR = crate::BitReader<Good>;
impl GoodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Good {
        match self.bits {
            true => Good::Ok,
            false => Good::NotOk,
        }
    }
    #[doc = "VREF voltage is good."]
    #[inline(always)]
    pub fn is_ok(&self) -> bool {
        *self == Good::Ok
    }
    #[doc = "VREF voltage is not good."]
    #[inline(always)]
    pub fn is_not_ok(&self) -> bool {
        *self == Good::NotOk
    }
}
impl R {
    #[doc = "Bit 0 - VREF settling / good status."]
    #[inline(always)]
    pub fn good(&self) -> GoodR {
        GoodR::new((self.bits & 1) != 0)
    }
}
#[doc = "VREF Status Register. This register contains VREF settling status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vrefsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VrefstaSpec;
impl crate::RegisterSpec for VrefstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vrefsta::R`](R) reader structure"]
impl crate::Readable for VrefstaSpec {}
#[doc = "`reset()` method sets VREFSTA to value 0"]
impl crate::Resettable for VrefstaSpec {
    const RESET_VALUE: u32 = 0;
}
