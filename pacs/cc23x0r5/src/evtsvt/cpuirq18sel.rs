#[doc = "Register `CPUIRQ18SEL` reader"]
pub type R = crate::R<Cpuirq18selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 55"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "55: LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    Lgpt3Comb = 55,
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
            55 => Some(Pubid::Lgpt3Comb),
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
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ18\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq18sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq18selSpec;
impl crate::RegisterSpec for Cpuirq18selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq18sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq18selSpec {}
#[doc = "`reset()` method sets CPUIRQ18SEL to value 0x37"]
impl crate::Resettable for Cpuirq18selSpec {
    const RESET_VALUE: u32 = 0x37;
}
