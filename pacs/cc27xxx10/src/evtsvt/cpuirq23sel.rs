#[doc = "Register `CPUIRQ23SEL` reader"]
pub type R = crate::R<Cpuirq23selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 69"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "69: SPI1 combined interrupt request, interrupt flags can be found here SPI1:MIS"]
    Spi1Comb = 69,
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
            69 => Some(Pubid::Spi1Comb),
            _ => None,
        }
    }
    #[doc = "SPI1 combined interrupt request, interrupt flags can be found here SPI1:MIS"]
    #[inline(always)]
    pub fn is_spi1_comb(&self) -> bool {
        *self == Pubid::Spi1Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ23\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq23sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq23selSpec;
impl crate::RegisterSpec for Cpuirq23selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq23sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq23selSpec {}
#[doc = "`reset()` method sets CPUIRQ23SEL to value 0x45"]
impl crate::Resettable for Cpuirq23selSpec {
    const RESET_VALUE: u32 = 0x45;
}
