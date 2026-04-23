#[doc = "Register `B1TRMC0` reader"]
pub type R = crate::R<B1trmc0Spec>;
#[doc = "Register `B1TRMC0` writer"]
pub type W = crate::W<B1trmc0Spec>;
#[doc = "Field `VAL` reader - Flash bank trim value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash bank trim value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Flash bank trim value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Flash bank trim value."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<B1trmc0Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "FLASH Bank 1 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`b1trmc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`b1trmc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct B1trmc0Spec;
impl crate::RegisterSpec for B1trmc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`b1trmc0::R`](R) reader structure"]
impl crate::Readable for B1trmc0Spec {}
#[doc = "`write(|w| ..)` method takes [`b1trmc0::W`](W) writer structure"]
impl crate::Writable for B1trmc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets B1TRMC0 to value 0"]
impl crate::Resettable for B1trmc0Spec {
    const RESET_VALUE: u32 = 0;
}
