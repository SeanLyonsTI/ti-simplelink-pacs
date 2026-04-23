#[doc = "Register `CPUIRQ20SEL` reader"]
pub type R = crate::R<Cpuirq20selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 66"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "66: I2S interrupt event, controlled by I2S:IRQMASK"]
    I2sIrq = 66,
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
            66 => Some(Pubid::I2sIrq),
            _ => None,
        }
    }
    #[doc = "I2S interrupt event, controlled by I2S:IRQMASK"]
    #[inline(always)]
    pub fn is_i2s_irq(&self) -> bool {
        *self == Pubid::I2sIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ20\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq20sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq20selSpec;
impl crate::RegisterSpec for Cpuirq20selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq20sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq20selSpec {}
#[doc = "`reset()` method sets CPUIRQ20SEL to value 0x42"]
impl crate::Resettable for Cpuirq20selSpec {
    const RESET_VALUE: u32 = 0x42;
}
