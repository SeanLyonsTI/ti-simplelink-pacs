#[doc = "Register `CPUIRQ27SEL` reader"]
pub type R = crate::R<Cpuirq27selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 73"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "73: HSM OTP IRQ"]
    HsmOtpIrq = 73,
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
            73 => Some(Pubid::HsmOtpIrq),
            _ => None,
        }
    }
    #[doc = "HSM OTP IRQ"]
    #[inline(always)]
    pub fn is_hsm_otp_irq(&self) -> bool {
        *self == Pubid::HsmOtpIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ27\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq27sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq27selSpec;
impl crate::RegisterSpec for Cpuirq27selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq27sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq27selSpec {}
#[doc = "`reset()` method sets CPUIRQ27SEL to value 0x49"]
impl crate::Resettable for Cpuirq27selSpec {
    const RESET_VALUE: u32 = 0x49;
}
