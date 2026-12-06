#[doc = "Register `ABORT` writer"]
pub type W = crate::W<AbortSpec>;
#[doc = "Abort AES operation Abort an ongoing AES operation. An abort will clear TXT, BUF, DMA, AUTOCFG registers\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abortaes {
    #[doc = "1: Aborts an ongoing AES operation"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Abortaes> for bool {
    #[inline(always)]
    fn from(variant: Abortaes) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ABORTAES` writer - Abort AES operation Abort an ongoing AES operation. An abort will clear TXT, BUF, DMA, AUTOCFG registers"]
pub type AbortaesW<'a, REG> = crate::BitWriter<'a, REG, Abortaes>;
impl<'a, REG> AbortaesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Aborts an ongoing AES operation"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Abortaes::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Abortaes::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Abort AES operation Abort an ongoing AES operation. An abort will clear TXT, BUF, DMA, AUTOCFG registers"]
    #[inline(always)]
    pub fn abortaes(&mut self) -> AbortaesW<'_, AbortSpec> {
        AbortaesW::new(self, 0)
    }
}
#[doc = "Abort This register is used to abort current AES operation.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`abort::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AbortSpec;
impl crate::RegisterSpec for AbortSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`abort::W`](W) writer structure"]
impl crate::Writable for AbortSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ABORT to value 0"]
impl crate::Resettable for AbortSpec {}
