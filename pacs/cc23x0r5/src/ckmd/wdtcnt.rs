#[doc = "Register `WDTCNT` reader"]
pub type R = crate::R<WdtcntSpec>;
#[doc = "Register `WDTCNT` writer"]
pub type W = crate::W<WdtcntSpec>;
#[doc = "Field `VAL` reader - Counter value. A write to this field immediately starts (or restarts) the counter. It will count down from the written value. If the counter reaches 0, a reset will be generated. A write value of 0 immediately generates a reset. This field is only writable if not locked. See WDTLOCK register. Writing this field will automatically activate the lock. A read returns the current value of the counter."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Counter value. A write to this field immediately starts (or restarts) the counter. It will count down from the written value. If the counter reaches 0, a reset will be generated. A write value of 0 immediately generates a reset. This field is only writable if not locked. See WDTLOCK register. Writing this field will automatically activate the lock. A read returns the current value of the counter."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Counter value. A write to this field immediately starts (or restarts) the counter. It will count down from the written value. If the counter reaches 0, a reset will be generated. A write value of 0 immediately generates a reset. This field is only writable if not locked. See WDTLOCK register. Writing this field will automatically activate the lock. A read returns the current value of the counter."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Counter value. A write to this field immediately starts (or restarts) the counter. It will count down from the written value. If the counter reaches 0, a reset will be generated. A write value of 0 immediately generates a reset. This field is only writable if not locked. See WDTLOCK register. Writing this field will automatically activate the lock. A read returns the current value of the counter."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, WdtcntSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "WDT counter value register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtcnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtcnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WdtcntSpec;
impl crate::RegisterSpec for WdtcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtcnt::R`](R) reader structure"]
impl crate::Readable for WdtcntSpec {}
#[doc = "`write(|w| ..)` method takes [`wdtcnt::W`](W) writer structure"]
impl crate::Writable for WdtcntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCNT to value 0"]
impl crate::Resettable for WdtcntSpec {}
