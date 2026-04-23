#[doc = "Register `CPUIRQ31SEL` reader"]
pub type R = crate::R<Cpuirq31selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 6"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "6: AON LPCMP interrupt, controlled by SYS0:LPCMPCFG"]
    AonLpmcmpIrq = 6,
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
            6 => Some(Pubid::AonLpmcmpIrq),
            _ => None,
        }
    }
    #[doc = "AON LPCMP interrupt, controlled by SYS0:LPCMPCFG"]
    #[inline(always)]
    pub fn is_aon_lpmcmp_irq(&self) -> bool {
        *self == Pubid::AonLpmcmpIrq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ31\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cpuirq31sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq31selSpec;
impl crate::RegisterSpec for Cpuirq31selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq31sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq31selSpec {}
#[doc = "`reset()` method sets CPUIRQ31SEL to value 0x06"]
impl crate::Resettable for Cpuirq31selSpec {
    const RESET_VALUE: u32 = 0x06;
}
