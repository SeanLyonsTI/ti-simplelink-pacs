#[doc = "Register `CPUIRQ15SEL` reader"]
pub type R = crate::R<Cpuirq15selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 24"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "24: ADC combined interrupt request, interrupt flags can be found here ADC:MIS0"]
    AdcComb = 24,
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
            24 => Some(Pubid::AdcComb),
            _ => None,
        }
    }
    #[doc = "ADC combined interrupt request, interrupt flags can be found here ADC:MIS0"]
    #[inline(always)]
    pub fn is_adc_comb(&self) -> bool {
        *self == Pubid::AdcComb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ15\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq15sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq15selSpec;
impl crate::RegisterSpec for Cpuirq15selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq15sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq15selSpec {}
#[doc = "`reset()` method sets CPUIRQ15SEL to value 0x18"]
impl crate::Resettable for Cpuirq15selSpec {
    const RESET_VALUE: u32 = 0x18;
}
