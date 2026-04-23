#[doc = "Register `ISET` reader"]
pub type R = crate::R<IsetSpec>;
#[doc = "Register `ISET` writer"]
pub type W = crate::W<IsetSpec>;
#[doc = "Set AES Done interrupt\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aesdone {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Aesdone> for bool {
    #[inline(always)]
    fn from(variant: Aesdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AESDONE` writer - Set AES Done interrupt"]
pub type AesdoneW<'a, REG> = crate::BitWriter<'a, REG, Aesdone>;
impl<'a, REG> AesdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Aesdone::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Aesdone::Noeff)
    }
}
#[doc = "Set AES Start interrupt\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aesstart {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Aesstart> for bool {
    #[inline(always)]
    fn from(variant: Aesstart) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AESSTART` writer - Set AES Start interrupt"]
pub type AesstartW<'a, REG> = crate::BitWriter<'a, REG, Aesstart>;
impl<'a, REG> AesstartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Aesstart::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Aesstart::Noeff)
    }
}
#[doc = "Set DMA Channel A Done interrupt\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chadone {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Chadone> for bool {
    #[inline(always)]
    fn from(variant: Chadone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHADONE` reader - Set DMA Channel A Done interrupt"]
pub type ChadoneR = crate::BitReader<Chadone>;
impl ChadoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chadone {
        match self.bits {
            true => Chadone::Set,
            false => Chadone::Noeff,
        }
    }
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Chadone::Set
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn is_noeff(&self) -> bool {
        *self == Chadone::Noeff
    }
}
#[doc = "Field `CHADONE` writer - Set DMA Channel A Done interrupt"]
pub type ChadoneW<'a, REG> = crate::BitWriter<'a, REG, Chadone>;
impl<'a, REG> ChadoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Chadone::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Chadone::Noeff)
    }
}
#[doc = "Set DMA Channel B Done interrupt\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chbdone {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Chbdone> for bool {
    #[inline(always)]
    fn from(variant: Chbdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHBDONE` reader - Set DMA Channel B Done interrupt"]
pub type ChbdoneR = crate::BitReader<Chbdone>;
impl ChbdoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chbdone {
        match self.bits {
            true => Chbdone::Set,
            false => Chbdone::Noeff,
        }
    }
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Chbdone::Set
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn is_noeff(&self) -> bool {
        *self == Chbdone::Noeff
    }
}
#[doc = "Field `CHBDONE` writer - Set DMA Channel B Done interrupt"]
pub type ChbdoneW<'a, REG> = crate::BitWriter<'a, REG, Chbdone>;
impl<'a, REG> ChbdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Chbdone::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Chbdone::Noeff)
    }
}
impl R {
    #[doc = "Bit 2 - Set DMA Channel A Done interrupt"]
    #[inline(always)]
    pub fn chadone(&self) -> ChadoneR {
        ChadoneR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set DMA Channel B Done interrupt"]
    #[inline(always)]
    pub fn chbdone(&self) -> ChbdoneR {
        ChbdoneR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Set AES Done interrupt"]
    #[inline(always)]
    #[must_use]
    pub fn aesdone(&mut self) -> AesdoneW<IsetSpec> {
        AesdoneW::new(self, 0)
    }
    #[doc = "Bit 1 - Set AES Start interrupt"]
    #[inline(always)]
    #[must_use]
    pub fn aesstart(&mut self) -> AesstartW<IsetSpec> {
        AesstartW::new(self, 1)
    }
    #[doc = "Bit 2 - Set DMA Channel A Done interrupt"]
    #[inline(always)]
    #[must_use]
    pub fn chadone(&mut self) -> ChadoneW<IsetSpec> {
        ChadoneW::new(self, 2)
    }
    #[doc = "Bit 3 - Set DMA Channel B Done interrupt"]
    #[inline(always)]
    #[must_use]
    pub fn chbdone(&mut self) -> ChbdoneW<IsetSpec> {
        ChbdoneW::new(self, 3)
    }
}
#[doc = "Interrupt Set register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`iset::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IsetSpec;
impl crate::RegisterSpec for IsetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iset::R`](R) reader structure"]
impl crate::Readable for IsetSpec {}
#[doc = "`write(|w| ..)` method takes [`iset::W`](W) writer structure"]
impl crate::Writable for IsetSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ISET to value 0"]
impl crate::Resettable for IsetSpec {
    const RESET_VALUE: u32 = 0;
}
