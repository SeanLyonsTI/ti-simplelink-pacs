#[doc = "Register `BAUDCOMP` reader"]
pub type R = crate::R<BaudcompSpec>;
#[doc = "Register `BAUDCOMP` writer"]
pub type W = crate::W<BaudcompSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`baudcomp::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`baudcomp::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaudcompSpec;
impl crate::RegisterSpec for BaudcompSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`baudcomp::R`](R) reader structure"]
impl crate::Readable for BaudcompSpec {}
#[doc = "`write(|w| ..)` method takes [`baudcomp::W`](W) writer structure"]
impl crate::Writable for BaudcompSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BAUDCOMP to value 0"]
impl crate::Resettable for BaudcompSpec {}
