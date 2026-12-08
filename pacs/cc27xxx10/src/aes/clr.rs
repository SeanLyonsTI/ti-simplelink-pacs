#[doc = "Register `CLR` writer"]
pub type W = crate::W<ClrSpec>;
#[doc = "Clear BUF\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buf {
    #[doc = "1: Clears BUF"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Buf> for bool {
    #[inline(always)]
    fn from(variant: Buf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUF` writer - Clear BUF"]
pub type BufW<'a, REG> = crate::BitWriter<'a, REG, Buf>;
impl<'a, REG> BufW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears BUF"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Buf::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Buf::Noeff)
    }
}
#[doc = "Clear TXT\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txt {
    #[doc = "1: Clears TXT"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Txt> for bool {
    #[inline(always)]
    fn from(variant: Txt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXT` writer - Clear TXT"]
pub type TxtW<'a, REG> = crate::BitWriter<'a, REG, Txt>;
impl<'a, REG> TxtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears TXT"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Txt::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Txt::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Clear BUF"]
    #[inline(always)]
    pub fn buf(&mut self) -> BufW<'_, ClrSpec> {
        BufW::new(self, 0)
    }
    #[doc = "Bit 1 - Clear TXT"]
    #[inline(always)]
    pub fn txt(&mut self) -> TxtW<'_, ClrSpec> {
        TxtW::new(self, 1)
    }
}
#[doc = "Clear This register is used to clear contents of TXT and BUF when STA.STATE = IDLE. If condition is not met, the contents remain unchanged.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClrSpec;
impl crate::RegisterSpec for ClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clr::W`](W) writer structure"]
impl crate::Writable for ClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLR to value 0"]
impl crate::Resettable for ClrSpec {}
