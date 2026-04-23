#[doc = "Register `CPUIRQ6SEL` reader"]
pub type R = crate::R<Cpuirq6selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 20"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "20: LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS0"]
    LrfdIrq0 = 20,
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
            20 => Some(Pubid::LrfdIrq0),
            _ => None,
        }
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS0"]
    #[inline(always)]
    pub fn is_lrfd_irq0(&self) -> bool {
        *self == Pubid::LrfdIrq0
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ6\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq6sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq6selSpec;
impl crate::RegisterSpec for Cpuirq6selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq6sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq6selSpec {}
#[doc = "`reset()` method sets CPUIRQ6SEL to value 0x14"]
impl crate::Resettable for Cpuirq6selSpec {
    const RESET_VALUE: u32 = 0x14;
}
