#[doc = "Register `STMPWCNT` reader"]
pub type R = crate::R<StmpwcntSpec>;
#[doc = "Field `CURRVALUE` reader - Current value of the WCLK counter"]
pub type CurrvalueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Current value of the WCLK counter"]
    #[inline(always)]
    pub fn currvalue(&self) -> CurrvalueR {
        CurrvalueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "This register gives the current value of WLCK counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwcnt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpwcntSpec;
impl crate::RegisterSpec for StmpwcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpwcnt::R`](R) reader structure"]
impl crate::Readable for StmpwcntSpec {}
#[doc = "`reset()` method sets STMPWCNT to value 0"]
impl crate::Resettable for StmpwcntSpec {
    const RESET_VALUE: u32 = 0;
}
