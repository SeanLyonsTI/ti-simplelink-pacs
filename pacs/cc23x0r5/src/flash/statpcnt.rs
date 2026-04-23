#[doc = "Register `STATPCNT` reader"]
pub type R = crate::R<StatpcntSpec>;
#[doc = "Current Pulse Counter Value\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pulsecnt {
    #[doc = "4095: Maximum value"]
    Maximum = 4095,
    #[doc = "0: Minimum value"]
    Minimum = 0,
}
impl From<Pulsecnt> for u16 {
    #[inline(always)]
    fn from(variant: Pulsecnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pulsecnt {
    type Ux = u16;
}
impl crate::IsEnum for Pulsecnt {}
#[doc = "Field `PULSECNT` reader - Current Pulse Counter Value"]
pub type PulsecntR = crate::FieldReader<Pulsecnt>;
impl PulsecntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pulsecnt> {
        match self.bits {
            4095 => Some(Pulsecnt::Maximum),
            0 => Some(Pulsecnt::Minimum),
            _ => None,
        }
    }
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Pulsecnt::Maximum
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Pulsecnt::Minimum
    }
}
impl R {
    #[doc = "Bits 0:11 - Current Pulse Counter Value"]
    #[inline(always)]
    pub fn pulsecnt(&self) -> PulsecntR {
        PulsecntR::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "Current Pulse Count Register: Read only register giving read access to the state machine current pulse count value for program/erase operations.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`statpcnt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatpcntSpec;
impl crate::RegisterSpec for StatpcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`statpcnt::R`](R) reader structure"]
impl crate::Readable for StatpcntSpec {}
#[doc = "`reset()` method sets STATPCNT to value 0"]
impl crate::Resettable for StatpcntSpec {
    const RESET_VALUE: u32 = 0;
}
