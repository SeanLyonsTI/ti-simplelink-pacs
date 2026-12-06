#[doc = "Register `LSESTART` writer"]
pub type W = crate::W<LsestartSpec>;
#[doc = "Field `START` writer - Internal. Only to be used through TI provided API."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INITDST` writer - Internal. Only to be used through TI provided API."]
pub type InitdstW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, LsestartSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn initdst(&mut self) -> InitdstW<'_, LsestartSpec> {
        InitdstW::new(self, 1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lsestart::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestartSpec;
impl crate::RegisterSpec for LsestartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`lsestart::W`](W) writer structure"]
impl crate::Writable for LsestartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LSESTART to value 0"]
impl crate::Resettable for LsestartSpec {}
