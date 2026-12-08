#[doc = "Register `C2CCNC` reader"]
pub type R = crate::R<C2ccncSpec>;
#[doc = "Register `C2CCNC` writer"]
pub type W = crate::W<C2ccncSpec>;
#[doc = "Field `VAL` reader - Capture Compare value. User defined compare value or channel-updated capture value. A read or write to this register will not clear the RIS.C2CC interrupt. Compare mode: VAL is compared against CNTR.VAL and an event is generated as specified by C2CFG.CCACT when these are equal. Capture mode: The current counter value is stored in VAL when a capture event occurs. C2CFG.CCACT determines if VAL is a signal period or a regular capture value."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Capture Compare value. User defined compare value or channel-updated capture value. A read or write to this register will not clear the RIS.C2CC interrupt. Compare mode: VAL is compared against CNTR.VAL and an event is generated as specified by C2CFG.CCACT when these are equal. Capture mode: The current counter value is stored in VAL when a capture event occurs. C2CFG.CCACT determines if VAL is a signal period or a regular capture value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Capture Compare value. User defined compare value or channel-updated capture value. A read or write to this register will not clear the RIS.C2CC interrupt. Compare mode: VAL is compared against CNTR.VAL and an event is generated as specified by C2CFG.CCACT when these are equal. Capture mode: The current counter value is stored in VAL when a capture event occurs. C2CFG.CCACT determines if VAL is a signal period or a regular capture value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Capture Compare value. User defined compare value or channel-updated capture value. A read or write to this register will not clear the RIS.C2CC interrupt. Compare mode: VAL is compared against CNTR.VAL and an event is generated as specified by C2CFG.CCACT when these are equal. Capture mode: The current counter value is stored in VAL when a capture event occurs. C2CFG.CCACT determines if VAL is a signal period or a regular capture value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, C2ccncSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Channel 2 Capture Compare No Clear\n\nYou can [`read`](crate::Reg::read) this register and get [`c2ccnc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`c2ccnc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct C2ccncSpec;
impl crate::RegisterSpec for C2ccncSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`c2ccnc::R`](R) reader structure"]
impl crate::Readable for C2ccncSpec {}
#[doc = "`write(|w| ..)` method takes [`c2ccnc::W`](W) writer structure"]
impl crate::Writable for C2ccncSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets C2CCNC to value 0"]
impl crate::Resettable for C2ccncSpec {}
