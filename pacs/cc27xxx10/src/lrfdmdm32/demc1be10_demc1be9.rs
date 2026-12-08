#[doc = "Register `DEMC1BE10_DEMC1BE9` reader"]
pub type R = crate::R<Demc1be10Demc1be9Spec>;
#[doc = "Register `DEMC1BE10_DEMC1BE9` writer"]
pub type W = crate::W<Demc1be10Demc1be9Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be10_demc1be9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1be10_demc1be9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be10Demc1be9Spec;
impl crate::RegisterSpec for Demc1be10Demc1be9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be10_demc1be9::R`](R) reader structure"]
impl crate::Readable for Demc1be10Demc1be9Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be10_demc1be9::W`](W) writer structure"]
impl crate::Writable for Demc1be10Demc1be9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BE10_DEMC1BE9 to value 0"]
impl crate::Resettable for Demc1be10Demc1be9Spec {}
