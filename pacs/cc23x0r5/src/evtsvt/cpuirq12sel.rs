#[doc = "Register `CPUIRQ12SEL` reader"]
pub type R = crate::R<Cpuirq12selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 24"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "24: Interrupt event from I2C0, interrupt flags can be found here I2C0:MIS"]
    I2c0Irq = 24,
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
            24 => Some(Pubid::I2c0Irq),
            _ => None,
        }
    }
    #[doc = "Interrupt event from I2C0, interrupt flags can be found here I2C0:MIS"]
    #[inline(always)]
    pub fn is_i2c0_irq(&self) -> bool {
        *self == Pubid::I2c0Irq
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ12\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq12sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq12selSpec;
impl crate::RegisterSpec for Cpuirq12selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq12sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq12selSpec {}
#[doc = "`reset()` method sets CPUIRQ12SEL to value 0x18"]
impl crate::Resettable for Cpuirq12selSpec {
    const RESET_VALUE: u32 = 0x18;
}
