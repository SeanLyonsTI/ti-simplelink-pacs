#[doc = "Register `TRG` reader"]
pub type R = crate::R<TrgSpec>;
#[doc = "Register `TRG` writer"]
pub type W = crate::W<TrgSpec>;
#[doc = "AES Operation Write an enumerated value to this field when STA.STATE = IDLE to manually trigger an AES operation. If condition is not met, the trigger is ignored. Non-enumerated values are ignored. Enumerated value indicates source of AES operation\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aesop {
    #[doc = "3: TXT = AES(KEY, TXT XOR BUF)"]
    Txtxbuf = 3,
    #[doc = "2: TXT = AES(KEY,BUF)"]
    Buf = 2,
    #[doc = "1: TXT = AES(KEY,TXT)"]
    Txt = 1,
}
impl From<Aesop> for u8 {
    #[inline(always)]
    fn from(variant: Aesop) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aesop {
    type Ux = u8;
}
impl crate::IsEnum for Aesop {}
#[doc = "Field `AESOP` writer - AES Operation Write an enumerated value to this field when STA.STATE = IDLE to manually trigger an AES operation. If condition is not met, the trigger is ignored. Non-enumerated values are ignored. Enumerated value indicates source of AES operation"]
pub type AesopW<'a, REG> = crate::FieldWriter<'a, REG, 2, Aesop>;
impl<'a, REG> AesopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TXT = AES(KEY, TXT XOR BUF)"]
    #[inline(always)]
    pub fn txtxbuf(self) -> &'a mut crate::W<REG> {
        self.variant(Aesop::Txtxbuf)
    }
    #[doc = "TXT = AES(KEY,BUF)"]
    #[inline(always)]
    pub fn buf(self) -> &'a mut crate::W<REG> {
        self.variant(Aesop::Buf)
    }
    #[doc = "TXT = AES(KEY,TXT)"]
    #[inline(always)]
    pub fn txt(self) -> &'a mut crate::W<REG> {
        self.variant(Aesop::Txt)
    }
}
#[doc = "Manually trigger channel B request\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmachb {
    #[doc = "1: Triggers channel B request"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmachb> for bool {
    #[inline(always)]
    fn from(variant: Dmachb) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMACHB` writer - Manually trigger channel B request"]
pub type DmachbW<'a, REG> = crate::BitWriter<'a, REG, Dmachb>;
impl<'a, REG> DmachbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Triggers channel B request"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dmachb::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmachb::Noeff)
    }
}
#[doc = "Manually trigger channel A request\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmacha {
    #[doc = "1: Triggers channel A request"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmacha> for bool {
    #[inline(always)]
    fn from(variant: Dmacha) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMACHA` writer - Manually trigger channel A request"]
pub type DmachaW<'a, REG> = crate::BitWriter<'a, REG, Dmacha>;
impl<'a, REG> DmachaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Triggers channel A request"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dmacha::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmacha::Noeff)
    }
}
impl W {
    #[doc = "Bits 0:1 - AES Operation Write an enumerated value to this field when STA.STATE = IDLE to manually trigger an AES operation. If condition is not met, the trigger is ignored. Non-enumerated values are ignored. Enumerated value indicates source of AES operation"]
    #[inline(always)]
    #[must_use]
    pub fn aesop(&mut self) -> AesopW<TrgSpec> {
        AesopW::new(self, 0)
    }
    #[doc = "Bit 2 - Manually trigger channel B request"]
    #[inline(always)]
    #[must_use]
    pub fn dmachb(&mut self) -> DmachbW<TrgSpec> {
        DmachbW::new(self, 2)
    }
    #[doc = "Bit 3 - Manually trigger channel A request"]
    #[inline(always)]
    #[must_use]
    pub fn dmacha(&mut self) -> DmachaW<TrgSpec> {
        DmachaW::new(self, 3)
    }
}
#[doc = "Trigger This register is used to manually trigger operations.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrgSpec;
impl crate::RegisterSpec for TrgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trg::R`](R) reader structure"]
impl crate::Readable for TrgSpec {}
#[doc = "`write(|w| ..)` method takes [`trg::W`](W) writer structure"]
impl crate::Writable for TrgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRG to value 0"]
impl crate::Resettable for TrgSpec {
    const RESET_VALUE: u32 = 0;
}
