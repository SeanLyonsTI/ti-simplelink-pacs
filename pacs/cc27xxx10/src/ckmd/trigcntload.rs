#[doc = "Register `TRIGCNTLOAD` reader"]
pub type R = crate::R<TrigcntloadSpec>;
#[doc = "Register `TRIGCNTLOAD` writer"]
pub type W = crate::W<TrigcntloadSpec>;
#[doc = "Field `CNT` reader - Number of stop events to ignore when \\[TDC.TRIGCNTCFG.EN\\]
is 1. To measure frequency of an event source: - Set start event equal to stop event. - Set CNT to number of periods to measure. Both 0 and 1 values measures a single event source period. To measure pulse width of an event source: - Set start event source equal to stop event source. - Select different polarity for start and stop event. - Set CNT to 0. To measure time from the start event to the Nth stop event when N $gt; 1: - Select different start and stop event source. - Set CNT to (N-1). See the Technical Reference Manual for event timing requirements. When \\[TDC.TRIGCNTCFG.EN\\]
is 1, CNT is loaded into \\[TDC.TRIGCNT.CNT\\]
at the start of the measurement."]
pub type CntR = crate::FieldReader<u16>;
#[doc = "Field `CNT` writer - Number of stop events to ignore when \\[TDC.TRIGCNTCFG.EN\\]
is 1. To measure frequency of an event source: - Set start event equal to stop event. - Set CNT to number of periods to measure. Both 0 and 1 values measures a single event source period. To measure pulse width of an event source: - Set start event source equal to stop event source. - Select different polarity for start and stop event. - Set CNT to 0. To measure time from the start event to the Nth stop event when N $gt; 1: - Select different start and stop event source. - Set CNT to (N-1). See the Technical Reference Manual for event timing requirements. When \\[TDC.TRIGCNTCFG.EN\\]
is 1, CNT is loaded into \\[TDC.TRIGCNT.CNT\\]
at the start of the measurement."]
pub type CntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Number of stop events to ignore when \\[TDC.TRIGCNTCFG.EN\\]
is 1. To measure frequency of an event source: - Set start event equal to stop event. - Set CNT to number of periods to measure. Both 0 and 1 values measures a single event source period. To measure pulse width of an event source: - Set start event source equal to stop event source. - Select different polarity for start and stop event. - Set CNT to 0. To measure time from the start event to the Nth stop event when N $gt; 1: - Select different start and stop event source. - Set CNT to (N-1). See the Technical Reference Manual for event timing requirements. When \\[TDC.TRIGCNTCFG.EN\\]
is 1, CNT is loaded into \\[TDC.TRIGCNT.CNT\\]
at the start of the measurement."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Number of stop events to ignore when \\[TDC.TRIGCNTCFG.EN\\]
is 1. To measure frequency of an event source: - Set start event equal to stop event. - Set CNT to number of periods to measure. Both 0 and 1 values measures a single event source period. To measure pulse width of an event source: - Set start event source equal to stop event source. - Select different polarity for start and stop event. - Set CNT to 0. To measure time from the start event to the Nth stop event when N $gt; 1: - Select different start and stop event source. - Set CNT to (N-1). See the Technical Reference Manual for event timing requirements. When \\[TDC.TRIGCNTCFG.EN\\]
is 1, CNT is loaded into \\[TDC.TRIGCNT.CNT\\]
at the start of the measurement."]
    #[inline(always)]
    #[must_use]
    pub fn cnt(&mut self) -> CntW<TrigcntloadSpec> {
        CntW::new(self, 0)
    }
}
#[doc = "Trigger Counter Load Stop-counter load.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trigcntload::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trigcntload::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrigcntloadSpec;
impl crate::RegisterSpec for TrigcntloadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trigcntload::R`](R) reader structure"]
impl crate::Readable for TrigcntloadSpec {}
#[doc = "`write(|w| ..)` method takes [`trigcntload::W`](W) writer structure"]
impl crate::Writable for TrigcntloadSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRIGCNTLOAD to value 0"]
impl crate::Resettable for TrigcntloadSpec {
    const RESET_VALUE: u32 = 0;
}
