#[doc = "Register `MULTCFG` reader"]
pub type R = crate::R<MultcfgSpec>;
#[doc = "Register `MULTCFG` writer"]
pub type W = crate::W<MultcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Signed = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Unsigned = 0,
}
impl From<Mode> for bool {
    #[inline(always)]
    fn from(variant: Mode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODE` reader - Internal. Only to be used through TI provided API."]
pub type ModeR = crate::BitReader<Mode>;
impl ModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode {
        match self.bits {
            true => Mode::Signed,
            false => Mode::Unsigned,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_signed(&self) -> bool {
        *self == Mode::Signed
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_unsigned(&self) -> bool {
        *self == Mode::Unsigned
    }
}
#[doc = "Field `MODE` writer - Internal. Only to be used through TI provided API."]
pub type ModeW<'a, REG> = crate::BitWriter<'a, REG, Mode>;
impl<'a, REG> ModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn signed(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Signed)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unsigned(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Unsigned)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode(&self) -> ModeR {
        ModeR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode(&mut self) -> ModeW<MultcfgSpec> {
        ModeW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`multcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`multcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MultcfgSpec;
impl crate::RegisterSpec for MultcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`multcfg::R`](R) reader structure"]
impl crate::Readable for MultcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`multcfg::W`](W) writer structure"]
impl crate::Writable for MultcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MULTCFG to value 0"]
impl crate::Resettable for MultcfgSpec {
    const RESET_VALUE: u32 = 0;
}
