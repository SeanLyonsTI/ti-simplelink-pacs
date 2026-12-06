#[doc = "Register `PREEVENT` reader"]
pub type R = crate::R<PreeventSpec>;
#[doc = "Register `PREEVENT` writer"]
pub type W = crate::W<PreeventSpec>;
#[doc = "Field `VAL` reader - Sets the HIGH time of the prescaler event output. Event goes high when the prescaler counter equals VAL. Event goes low when prescaler counter is 0. Note: - Can be used to precharge or turn an external component on for a short time before sampling, like in QDEC. - If there is a requirement to create such events that have very short periods compared to timer clock period, use two timers. One timer acts as prescaler and event generator for another timer."]
pub type ValR = crate::FieldReader;
#[doc = "Field `VAL` writer - Sets the HIGH time of the prescaler event output. Event goes high when the prescaler counter equals VAL. Event goes low when prescaler counter is 0. Note: - Can be used to precharge or turn an external component on for a short time before sampling, like in QDEC. - If there is a requirement to create such events that have very short periods compared to timer clock period, use two timers. One timer acts as prescaler and event generator for another timer."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Sets the HIGH time of the prescaler event output. Event goes high when the prescaler counter equals VAL. Event goes low when prescaler counter is 0. Note: - Can be used to precharge or turn an external component on for a short time before sampling, like in QDEC. - If there is a requirement to create such events that have very short periods compared to timer clock period, use two timers. One timer acts as prescaler and event generator for another timer."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Sets the HIGH time of the prescaler event output. Event goes high when the prescaler counter equals VAL. Event goes low when prescaler counter is 0. Note: - Can be used to precharge or turn an external component on for a short time before sampling, like in QDEC. - If there is a requirement to create such events that have very short periods compared to timer clock period, use two timers. One timer acts as prescaler and event generator for another timer."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, PreeventSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Prescaler Event This register is used to output a logic high signal before the zero crossing of the prescaler counter. The output is routed to the IOC.\n\nYou can [`read`](crate::Reg::read) this register and get [`preevent::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`preevent::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PreeventSpec;
impl crate::RegisterSpec for PreeventSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`preevent::R`](R) reader structure"]
impl crate::Readable for PreeventSpec {}
#[doc = "`write(|w| ..)` method takes [`preevent::W`](W) writer structure"]
impl crate::Writable for PreeventSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PREEVENT to value 0"]
impl crate::Resettable for PreeventSpec {}
