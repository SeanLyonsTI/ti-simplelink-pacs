#[doc = "Register `CPUIRQ21SEL` reader"]
pub type R = crate::R<Cpuirq21selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 67"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "67: MCAN interrupt event, interrupt flags can be found here MCAN:MIS0"]
    CanIrq = 67,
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
            67 => Some(Pubid::CanIrq),
            _ => None,
        }
    }
    #[doc = "MCAN interrupt event, interrupt flags can be found here MCAN:MIS0"]
    #[inline(always)]
    pub fn is_can_irq(&self) -> bool {
        *self == Pubid::CanIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ21\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq21sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq21selSpec;
impl crate::RegisterSpec for Cpuirq21selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq21sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq21selSpec {}
#[doc = "`reset()` method sets CPUIRQ21SEL to value 0x43"]
impl crate::Resettable for Cpuirq21selSpec {
    const RESET_VALUE: u32 = 0x43;
}
