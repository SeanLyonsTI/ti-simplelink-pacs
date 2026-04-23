#[doc = "Register `CPUIRQ19SEL` reader"]
pub type R = crate::R<Cpuirq19selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 63"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "63: LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    Lgpt3Comb = 63,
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
            63 => Some(Pubid::Lgpt3Comb),
            _ => None,
        }
    }
    #[doc = "LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    #[inline(always)]
    pub fn is_lgpt3_comb(&self) -> bool {
        *self == Pubid::Lgpt3Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ19\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq19sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq19selSpec;
impl crate::RegisterSpec for Cpuirq19selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq19sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq19selSpec {}
#[doc = "`reset()` method sets CPUIRQ19SEL to value 0x3f"]
impl crate::Resettable for Cpuirq19selSpec {
    const RESET_VALUE: u32 = 0x3f;
}
