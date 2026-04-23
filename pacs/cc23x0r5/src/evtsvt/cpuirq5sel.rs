#[doc = "Register `CPUIRQ5SEL` reader"]
pub type R = crate::R<Cpuirq5selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 9"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "9: GPIO combined wake up interrupt, interrupt flags can be found here GPIO:MIS"]
    GpioComb = 9,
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
            9 => Some(Pubid::GpioComb),
            _ => None,
        }
    }
    #[doc = "GPIO combined wake up interrupt, interrupt flags can be found here GPIO:MIS"]
    #[inline(always)]
    pub fn is_gpio_comb(&self) -> bool {
        *self == Pubid::GpioComb
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ5\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq5sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq5selSpec;
impl crate::RegisterSpec for Cpuirq5selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq5sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq5selSpec {}
#[doc = "`reset()` method sets CPUIRQ5SEL to value 0x09"]
impl crate::Resettable for Cpuirq5selSpec {
    const RESET_VALUE: u32 = 0x09;
}
