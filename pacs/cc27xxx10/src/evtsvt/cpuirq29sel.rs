#[doc = "Register `CPUIRQ29SEL` reader"]
pub type R = crate::R<Cpuirq29selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "3: CKMD combined interrupt request, interrupt flags can be found here CKMD:MIS"]
    AonCkmComb = 3,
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
            3 => Some(Pubid::AonCkmComb),
            _ => None,
        }
    }
    #[doc = "CKMD combined interrupt request, interrupt flags can be found here CKMD:MIS"]
    #[inline(always)]
    pub fn is_aon_ckm_comb(&self) -> bool {
        *self == Pubid::AonCkmComb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ29\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq29sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq29selSpec;
impl crate::RegisterSpec for Cpuirq29selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq29sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq29selSpec {}
#[doc = "`reset()` method sets CPUIRQ29SEL to value 0x03"]
impl crate::Resettable for Cpuirq29selSpec {
    const RESET_VALUE: u32 = 0x03;
}
