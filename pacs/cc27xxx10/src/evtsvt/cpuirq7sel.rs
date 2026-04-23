#[doc = "Register `CPUIRQ7SEL` reader"]
pub type R = crate::R<Cpuirq7selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 21"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "21: LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS1"]
    LrfdIrq1 = 21,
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
            21 => Some(Pubid::LrfdIrq1),
            _ => None,
        }
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS1"]
    #[inline(always)]
    pub fn is_lrfd_irq1(&self) -> bool {
        *self == Pubid::LrfdIrq1
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ7\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq7sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq7selSpec;
impl crate::RegisterSpec for Cpuirq7selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq7sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq7selSpec {}
#[doc = "`reset()` method sets CPUIRQ7SEL to value 0x15"]
impl crate::Resettable for Cpuirq7selSpec {
    const RESET_VALUE: u32 = 0x15;
}
