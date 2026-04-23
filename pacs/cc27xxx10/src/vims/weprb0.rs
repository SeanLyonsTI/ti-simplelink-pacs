#[doc = "Register `WEPRB0` reader"]
pub type R = crate::R<Weprb0Spec>;
#[doc = "Register `WEPRB0` writer"]
pub type W = crate::W<Weprb0Spec>;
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
    #[must_use]
    pub fn val(&mut self) -> ValW<Weprb0Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Write Erase Protect Main Bank 0. This register allows physical bank 0 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors. First 4-bit are reserved if physical Bank 0 is logical bank 0 CTL.SWAP = 0. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`weprb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`weprb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Weprb0Spec;
impl crate::RegisterSpec for Weprb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`weprb0::R`](R) reader structure"]
impl crate::Readable for Weprb0Spec {}
#[doc = "`write(|w| ..)` method takes [`weprb0::W`](W) writer structure"]
impl crate::Writable for Weprb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets WEPRB0 to value 0xffff_ffff"]
impl crate::Resettable for Weprb0Spec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
