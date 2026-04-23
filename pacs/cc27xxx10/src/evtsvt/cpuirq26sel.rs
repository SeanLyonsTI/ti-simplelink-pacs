#[doc = "Register `CPUIRQ26SEL` reader"]
pub type R = crate::R<Cpuirq26selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 72"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "72: HSM Non-secure IRQ"]
    HsmNonsecIrq = 72,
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
            72 => Some(Pubid::HsmNonsecIrq),
            _ => None,
        }
    }
    #[doc = "HSM Non-secure IRQ"]
    #[inline(always)]
    pub fn is_hsm_nonsec_irq(&self) -> bool {
        *self == Pubid::HsmNonsecIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ26\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq26sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq26selSpec;
impl crate::RegisterSpec for Cpuirq26selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq26sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq26selSpec {}
#[doc = "`reset()` method sets CPUIRQ26SEL to value 0x48"]
impl crate::Resettable for Cpuirq26selSpec {
    const RESET_VALUE: u32 = 0x48;
}
