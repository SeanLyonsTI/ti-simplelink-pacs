#[doc = "Register `LSESTART` writer"]
pub type W = crate::W<LsestartSpec>;
#[doc = "Field `START` writer - Internal. Only to be used through TI provided API."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INITDST` writer - Internal. Only to be used through TI provided API."]
pub type InitdstW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn start(&mut self) -> StartW<LsestartSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn initdst(&mut self) -> InitdstW<LsestartSpec> {
        InitdstW::new(self, 1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestart::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestartSpec;
impl crate::RegisterSpec for LsestartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`lsestart::W`](W) writer structure"]
impl crate::Writable for LsestartSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSESTART to value 0"]
impl crate::Resettable for LsestartSpec {
    const RESET_VALUE: u32 = 0;
}
