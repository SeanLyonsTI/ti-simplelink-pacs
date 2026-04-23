#[doc = "Register `STMPWCNTCAPT0` reader"]
pub type R = crate::R<Stmpwcntcapt0Spec>;
#[doc = "Field `CAPT_VALUE` reader - The value of the samplestamp WCLK counter (STMPWCNT.CURRVALUE) last time an event was pulsed. This number corresponds to the number of positive WCLK edges since the samplestamp generator was enabled (not taking modification through STMPWADD/STMPWSET into account). The value is cleared when STMPCTL.STMPEN = 0."]
pub type CaptValueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - The value of the samplestamp WCLK counter (STMPWCNT.CURRVALUE) last time an event was pulsed. This number corresponds to the number of positive WCLK edges since the samplestamp generator was enabled (not taking modification through STMPWADD/STMPWSET into account). The value is cleared when STMPCTL.STMPEN = 0."]
    #[inline(always)]
    pub fn capt_value(&self) -> CaptValueR {
        CaptValueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "This register gives the captured WCLK counter value, capture channel 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwcntcapt0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Stmpwcntcapt0Spec;
impl crate::RegisterSpec for Stmpwcntcapt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpwcntcapt0::R`](R) reader structure"]
impl crate::Readable for Stmpwcntcapt0Spec {}
#[doc = "`reset()` method sets STMPWCNTCAPT0 to value 0"]
impl crate::Resettable for Stmpwcntcapt0Spec {
    const RESET_VALUE: u32 = 0;
}
