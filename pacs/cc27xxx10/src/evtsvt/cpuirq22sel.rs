#[doc = "Register `CPUIRQ22SEL` reader"]
pub type R = crate::R<Cpuirq22selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 53"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "53: UART1 combined interrupt, interrupt flags are found here UART1:MIS"]
    Uart1Comb = 53,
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
            53 => Some(Pubid::Uart1Comb),
            _ => None,
        }
    }
    #[doc = "UART1 combined interrupt, interrupt flags are found here UART1:MIS"]
    #[inline(always)]
    pub fn is_uart1_comb(&self) -> bool {
        *self == Pubid::Uart1Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ22\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq22sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq22selSpec;
impl crate::RegisterSpec for Cpuirq22selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq22sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq22selSpec {}
#[doc = "`reset()` method sets CPUIRQ22SEL to value 0x35"]
impl crate::Resettable for Cpuirq22selSpec {
    const RESET_VALUE: u32 = 0x35;
}
