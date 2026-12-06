#[doc = "Register `WEPRB` reader"]
pub type R = crate::R<WeprbSpec>;
#[doc = "Register `WEPRB` writer"]
pub type W = crate::W<WeprbSpec>;
#[doc = "Field `VAL` reader - Flash write/erase protection configuration value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash write/erase protection configuration value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, WeprbSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Flash main region write/erase protection for remaining sectors. Each bit corresponds to 8 sectors. Bit 0 corresponds to sector 32-39, bit 1 corresponds to sector 40-47 and so on. This register is sticky when written with value 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`weprb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`weprb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WeprbSpec;
impl crate::RegisterSpec for WeprbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`weprb::R`](R) reader structure"]
impl crate::Readable for WeprbSpec {}
#[doc = "`write(|w| ..)` method takes [`weprb::W`](W) writer structure"]
impl crate::Writable for WeprbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRB to value 0x0fff_ffff"]
impl crate::Resettable for WeprbSpec {
    const RESET_VALUE: u32 = 0x0fff_ffff;
}
