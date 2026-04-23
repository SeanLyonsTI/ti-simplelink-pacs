#[doc = "Register `CPUIRQ11SEL` reader"]
pub type R = crate::R<Cpuirq11selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 23"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "23: UART0 combined interrupt, interrupt flags are found here UART0:MIS"]
    Uart0Comb = 23,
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
            23 => Some(Pubid::Uart0Comb),
            _ => None,
        }
    }
    #[doc = "UART0 combined interrupt, interrupt flags are found here UART0:MIS"]
    #[inline(always)]
    pub fn is_uart0_comb(&self) -> bool {
        *self == Pubid::Uart0Comb
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ11\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq11sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq11selSpec;
impl crate::RegisterSpec for Cpuirq11selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq11sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq11selSpec {}
#[doc = "`reset()` method sets CPUIRQ11SEL to value 0x17"]
impl crate::Resettable for Cpuirq11selSpec {
    const RESET_VALUE: u32 = 0x17;
}
