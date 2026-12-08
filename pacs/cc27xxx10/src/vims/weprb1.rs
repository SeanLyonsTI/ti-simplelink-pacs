#[doc = "Register `WEPRB1` reader"]
pub type R = crate::R<Weprb1Spec>;
#[doc = "Register `WEPRB1` writer"]
pub type W = crate::W<Weprb1Spec>;
#[doc = "Field `VAL` reader - Flash write/erase protection configuration value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash write/erase protection configuration value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Weprb1Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Write Erase Protect Main Bank 1. This register allows physical bank 1 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 1 is logical bank 0 CTL.SWAP = 1. This register is sticky 0\n\nYou can [`read`](crate::Reg::read) this register and get [`weprb1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`weprb1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Weprb1Spec;
impl crate::RegisterSpec for Weprb1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`weprb1::R`](R) reader structure"]
impl crate::Readable for Weprb1Spec {}
#[doc = "`write(|w| ..)` method takes [`weprb1::W`](W) writer structure"]
impl crate::Writable for Weprb1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRB1 to value 0xffff_ffff"]
impl crate::Resettable for Weprb1Spec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
