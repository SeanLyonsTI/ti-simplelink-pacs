#[doc = "Register `CPUIRQ32SEL` reader"]
pub type R = crate::R<Cpuirq32selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "7: IOC synchronous combined event, controlled by IOC:EVTCFG"]
    AonIocComb = 7,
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
            7 => Some(Pubid::AonIocComb),
            _ => None,
        }
    }
    #[doc = "IOC synchronous combined event, controlled by IOC:EVTCFG"]
    #[inline(always)]
    pub fn is_aon_ioc_comb(&self) -> bool {
        *self == Pubid::AonIocComb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ32\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq32sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq32selSpec;
impl crate::RegisterSpec for Cpuirq32selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq32sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq32selSpec {}
#[doc = "`reset()` method sets CPUIRQ32SEL to value 0x07"]
impl crate::Resettable for Cpuirq32selSpec {
    const RESET_VALUE: u32 = 0x07;
}
