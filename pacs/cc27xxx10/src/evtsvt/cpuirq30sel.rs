#[doc = "Register `CPUIRQ30SEL` reader"]
pub type R = crate::R<Cpuirq30selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 4"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "4: AON_RTC event, controlled by the RTC:IMASK setting"]
    AonRtcComb = 4,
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
            4 => Some(Pubid::AonRtcComb),
            _ => None,
        }
    }
    #[doc = "AON_RTC event, controlled by the RTC:IMASK setting"]
    #[inline(always)]
    pub fn is_aon_rtc_comb(&self) -> bool {
        *self == Pubid::AonRtcComb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ30\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq30sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq30selSpec;
impl crate::RegisterSpec for Cpuirq30selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq30sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq30selSpec {}
#[doc = "`reset()` method sets CPUIRQ30SEL to value 0x04"]
impl crate::Resettable for Cpuirq30selSpec {
    const RESET_VALUE: u32 = 0x04;
}
