#[doc = "Register `CPUIRQ24SEL` reader"]
pub type R = crate::R<Cpuirq24selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 70"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "70: APU IRQ"]
    ApuIrq = 70,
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
            70 => Some(Pubid::ApuIrq),
            _ => None,
        }
    }
    #[doc = "APU IRQ"]
    #[inline(always)]
    pub fn is_apu_irq(&self) -> bool {
        *self == Pubid::ApuIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ24\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq24sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq24selSpec;
impl crate::RegisterSpec for Cpuirq24selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq24sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq24selSpec {}
#[doc = "`reset()` method sets CPUIRQ24SEL to value 0x46"]
impl crate::Resettable for Cpuirq24selSpec {
    const RESET_VALUE: u32 = 0x46;
}
