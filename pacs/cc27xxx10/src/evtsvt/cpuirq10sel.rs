#[doc = "Register `CPUIRQ10SEL` reader"]
pub type R = crate::R<Cpuirq10selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 23"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "23: SPI0 combined interrupt request, interrupt flags can be found here SPI0:MIS"]
    Spi0Comb = 23,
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
            23 => Some(Pubid::Spi0Comb),
            _ => None,
        }
    }
    #[doc = "SPI0 combined interrupt request, interrupt flags can be found here SPI0:MIS"]
    #[inline(always)]
    pub fn is_spi0_comb(&self) -> bool {
        *self == Pubid::Spi0Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ10\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq10sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq10selSpec;
impl crate::RegisterSpec for Cpuirq10selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq10sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq10selSpec {}
#[doc = "`reset()` method sets CPUIRQ10SEL to value 0x17"]
impl crate::Resettable for Cpuirq10selSpec {
    const RESET_VALUE: u32 = 0x17;
}
