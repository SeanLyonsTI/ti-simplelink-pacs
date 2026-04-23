#[doc = "Register `CPUIRQ28SEL` reader"]
pub type R = crate::R<Cpuirq28selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "2: PMU combined interrupt request for BATMON, interrupt flags can be found here PMUD:EVENT"]
    AonPmuComb = 2,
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
            2 => Some(Pubid::AonPmuComb),
            _ => None,
        }
    }
    #[doc = "PMU combined interrupt request for BATMON, interrupt flags can be found here PMUD:EVENT"]
    #[inline(always)]
    pub fn is_aon_pmu_comb(&self) -> bool {
        *self == Pubid::AonPmuComb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ28\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq28sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq28selSpec;
impl crate::RegisterSpec for Cpuirq28selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq28sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq28selSpec {}
#[doc = "`reset()` method sets CPUIRQ28SEL to value 0x02"]
impl crate::Resettable for Cpuirq28selSpec {
    const RESET_VALUE: u32 = 0x02;
}
