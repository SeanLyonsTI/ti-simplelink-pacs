#[doc = "Register `STMPXCNTCAPT0` reader"]
pub type R = crate::R<Stmpxcntcapt0Spec>;
#[doc = "Field `CAPTVALUE` reader - The value of the samplestamp XOSC counter (STMPXCNT.CURRVALUE) last time an event was pulsed. This number corresponds to the number of 24 MHz clock cycles since the last positive edge of the selected WCLK. The value is cleared when STMPCTL.STMPEN = 0. Note: Due to buffering and synchronization, WCLK is delayed by a small number of BCLK periods and clk periods. Note: When calculating the fractional part of the sample stamp, STMPXPER may be less than this bit field."]
pub type CaptvalueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - The value of the samplestamp XOSC counter (STMPXCNT.CURRVALUE) last time an event was pulsed. This number corresponds to the number of 24 MHz clock cycles since the last positive edge of the selected WCLK. The value is cleared when STMPCTL.STMPEN = 0. Note: Due to buffering and synchronization, WCLK is delayed by a small number of BCLK periods and clk periods. Note: When calculating the fractional part of the sample stamp, STMPXPER may be less than this bit field."]
    #[inline(always)]
    pub fn captvalue(&self) -> CaptvalueR {
        CaptvalueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "This register gives the captured XOSC counter value, capture channel 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxcntcapt0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Stmpxcntcapt0Spec;
impl crate::RegisterSpec for Stmpxcntcapt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpxcntcapt0::R`](R) reader structure"]
impl crate::Readable for Stmpxcntcapt0Spec {}
#[doc = "`reset()` method sets STMPXCNTCAPT0 to value 0"]
impl crate::Resettable for Stmpxcntcapt0Spec {
    const RESET_VALUE: u32 = 0;
}
