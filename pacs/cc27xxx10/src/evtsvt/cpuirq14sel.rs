#[doc = "Register `CPUIRQ14SEL` reader"]
pub type R = crate::R<Cpuirq14selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 27"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "27: LGPT1 combined interrupt, interrupt flags are found here LGPT1:MIS"]
    Lgpt1Comb = 27,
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
            27 => Some(Pubid::Lgpt1Comb),
            _ => None,
        }
    }
    #[doc = "LGPT1 combined interrupt, interrupt flags are found here LGPT1:MIS"]
    #[inline(always)]
    pub fn is_lgpt1_comb(&self) -> bool {
        *self == Pubid::Lgpt1Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ14\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq14sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq14selSpec;
impl crate::RegisterSpec for Cpuirq14selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq14sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq14selSpec {}
#[doc = "`reset()` method sets CPUIRQ14SEL to value 0x1b"]
impl crate::Resettable for Cpuirq14selSpec {
    const RESET_VALUE: u32 = 0x1b;
}
