#[doc = "Register `PRECNTR` reader"]
pub type R = crate::R<PrecntrSpec>;
#[doc = "Register `PRECNTR` writer"]
pub type W = crate::W<PrecntrSpec>;
#[doc = "Field `CNT` reader - Prescaler counter value. Write a 1 to CAPT to capture the value of the 16-bit prescaler counter into CNT. Read CNT to get the captured value. The read value gets 1 LSB uncertainty if the event source level rises when you release the reset. The read value gets 1 LSB uncertainty if the event source level rises when you capture the prescaler counter. Please note the following: - The prescaler counter is reset to 3 by \\[TDC.PRECTL.RESET_N\\]. - The captured value is 3 when the number of rising edges on prescaler input is less than 3. Otherwise, captured value equals number of event pulses."]
pub type CntR = crate::FieldReader<u16>;
#[doc = "Field `CAPT` writer - Prescaler counter capture strobe. Write a 1 to CAPT to capture the value of the 16-bit prescaler counter into CNT. Read CNT to get the captured value."]
pub type CaptW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - Prescaler counter value. Write a 1 to CAPT to capture the value of the 16-bit prescaler counter into CNT. Read CNT to get the captured value. The read value gets 1 LSB uncertainty if the event source level rises when you release the reset. The read value gets 1 LSB uncertainty if the event source level rises when you capture the prescaler counter. Please note the following: - The prescaler counter is reset to 3 by \\[TDC.PRECTL.RESET_N\\]. - The captured value is 3 when the number of rising edges on prescaler input is less than 3. Otherwise, captured value equals number of event pulses."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 16 - Prescaler counter capture strobe. Write a 1 to CAPT to capture the value of the 16-bit prescaler counter into CNT. Read CNT to get the captured value."]
    #[inline(always)]
    #[must_use]
    pub fn capt(&mut self) -> CaptW<PrecntrSpec> {
        CaptW::new(self, 16)
    }
}
#[doc = "Prescaler Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`precntr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`precntr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PrecntrSpec;
impl crate::RegisterSpec for PrecntrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`precntr::R`](R) reader structure"]
impl crate::Readable for PrecntrSpec {}
#[doc = "`write(|w| ..)` method takes [`precntr::W`](W) writer structure"]
impl crate::Writable for PrecntrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRECNTR to value 0"]
impl crate::Resettable for PrecntrSpec {
    const RESET_VALUE: u32 = 0;
}
