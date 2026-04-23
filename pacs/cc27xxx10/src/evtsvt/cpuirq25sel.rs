#[doc = "Register `CPUIRQ25SEL` reader"]
pub type R = crate::R<Cpuirq25selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 71"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "71: HSM Secure IRQ"]
    HsmSecIrq = 71,
}
impl From<Pubid> for u8 {
    #[inline(always)]
    fn from(variant: Pubid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pubid {
    type Ux = u8;
}
impl crate::IsEnum for Pubid {}
#[doc = "Field `PUBID` reader - Read only selection value"]
pub type PubidR = crate::FieldReader<Pubid>;
impl PubidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pubid> {
        match self.bits {
            71 => Some(Pubid::HsmSecIrq),
            _ => None,
        }
    }
    #[doc = "HSM Secure IRQ"]
    #[inline(always)]
    pub fn is_hsm_sec_irq(&self) -> bool {
        *self == Pubid::HsmSecIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ25\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq25sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq25selSpec;
impl crate::RegisterSpec for Cpuirq25selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq25sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq25selSpec {}
#[doc = "`reset()` method sets CPUIRQ25SEL to value 0x47"]
impl crate::Resettable for Cpuirq25selSpec {
    const RESET_VALUE: u32 = 0x47;
}
