#[doc = "Register `WUSTA` reader"]
pub type R = crate::R<WustaSpec>;
#[doc = "This field shows the device wakeup source.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    #[doc = "2: Wakeup from STANDBY mode."]
    Stby = 2,
    #[doc = "1: Wakeup from system reset / SHUTDOWN mode. See RSTSTA for more status information."]
    RstShtdwn = 1,
}
impl From<Src> for u8 {
    #[inline(always)]
    fn from(variant: Src) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Src {
    type Ux = u8;
}
impl crate::IsEnum for Src {}
#[doc = "Field `SRC` reader - This field shows the device wakeup source."]
pub type SrcR = crate::FieldReader<Src>;
impl SrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Src> {
        match self.bits {
            2 => Some(Src::Stby),
            1 => Some(Src::RstShtdwn),
            _ => None,
        }
    }
    #[doc = "Wakeup from STANDBY mode."]
    #[inline(always)]
    pub fn is_stby(&self) -> bool {
        *self == Src::Stby
    }
    #[doc = "Wakeup from system reset / SHUTDOWN mode. See RSTSTA for more status information."]
    #[inline(always)]
    pub fn is_rst_shtdwn(&self) -> bool {
        *self == Src::RstShtdwn
    }
}
impl R {
    #[doc = "Bits 0:1 - This field shows the device wakeup source."]
    #[inline(always)]
    pub fn src(&self) -> SrcR {
        SrcR::new((self.bits & 3) as u8)
    }
}
#[doc = "Wakeup Status Register This register shows the device wakeup source. Used to distinguish between wakeup from STANDBY, SHUTDOWN and reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wusta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WustaSpec;
impl crate::RegisterSpec for WustaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wusta::R`](R) reader structure"]
impl crate::Readable for WustaSpec {}
#[doc = "`reset()` method sets WUSTA to value 0x01"]
impl crate::Resettable for WustaSpec {
    const RESET_VALUE: u32 = 0x01;
}
