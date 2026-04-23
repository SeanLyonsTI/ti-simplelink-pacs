#[doc = "Register `STMPXCNT` reader"]
pub type R = crate::R<StmpxcntSpec>;
#[doc = "Field `CURRVALUE` reader - Current value of the XOSC counter, latched when reading STMPWCNT."]
pub type CurrvalueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Current value of the XOSC counter, latched when reading STMPWCNT."]
    #[inline(always)]
    pub fn currvalue(&self) -> CurrvalueR {
        CurrvalueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "This register gives the current value XOSC counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxcnt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpxcntSpec;
impl crate::RegisterSpec for StmpxcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpxcnt::R`](R) reader structure"]
impl crate::Readable for StmpxcntSpec {}
#[doc = "`reset()` method sets STMPXCNT to value 0"]
impl crate::Resettable for StmpxcntSpec {
    const RESET_VALUE: u32 = 0;
}
