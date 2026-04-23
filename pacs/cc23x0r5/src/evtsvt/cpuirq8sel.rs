#[doc = "Register `CPUIRQ8SEL` reader"]
pub type R = crate::R<Cpuirq8selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 20"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "20: DMA combined done interrupt, corresponding flags can be found here DMA:REQDONE"]
    DmaDoneComb = 20,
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
            20 => Some(Pubid::DmaDoneComb),
            _ => None,
        }
    }
    #[doc = "DMA combined done interrupt, corresponding flags can be found here DMA:REQDONE"]
    #[inline(always)]
    pub fn is_dma_done_comb(&self) -> bool {
        *self == Pubid::DmaDoneComb
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ8\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq8sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq8selSpec;
impl crate::RegisterSpec for Cpuirq8selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq8sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq8selSpec {}
#[doc = "`reset()` method sets CPUIRQ8SEL to value 0x14"]
impl crate::Resettable for Cpuirq8selSpec {
    const RESET_VALUE: u32 = 0x14;
}
