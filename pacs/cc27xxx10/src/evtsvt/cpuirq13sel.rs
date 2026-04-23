#[doc = "Register `CPUIRQ13SEL` reader"]
pub type R = crate::R<Cpuirq13selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 26"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "26: LGPT0 combined interrupt, interrupt flags are found here LGPT0:MIS"]
    Lgpt0Comb = 26,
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
            26 => Some(Pubid::Lgpt0Comb),
            _ => None,
        }
    }
    #[doc = "LGPT0 combined interrupt, interrupt flags are found here LGPT0:MIS"]
    #[inline(always)]
    pub fn is_lgpt0_comb(&self) -> bool {
        *self == Pubid::Lgpt0Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ13\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq13sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq13selSpec;
impl crate::RegisterSpec for Cpuirq13selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq13sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq13selSpec {}
#[doc = "`reset()` method sets CPUIRQ13SEL to value 0x1a"]
impl crate::Resettable for Cpuirq13selSpec {
    const RESET_VALUE: u32 = 0x1a;
}
