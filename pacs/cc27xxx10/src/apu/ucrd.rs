#[doc = "Register `UCRD` reader"]
pub type R = crate::R<UcrdSpec>;
#[doc = "Register `UCRD` writer"]
pub type W = crate::W<UcrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Rot = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Vect = 0,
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
            true => Mode::Rot,
            false => Mode::Vect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rot(&self) -> bool {
        *self == Mode::Rot
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vect(&self) -> bool {
        *self == Mode::Vect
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
    pub fn rot(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Rot)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vect(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Vect)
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
    pub fn mode(&mut self) -> ModeW<UcrdSpec> {
        ModeW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ucrd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ucrd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UcrdSpec;
impl crate::RegisterSpec for UcrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ucrd::R`](R) reader structure"]
impl crate::Readable for UcrdSpec {}
#[doc = "`write(|w| ..)` method takes [`ucrd::W`](W) writer structure"]
impl crate::Writable for UcrdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets UCRD to value 0"]
impl crate::Resettable for UcrdSpec {
    const RESET_VALUE: u32 = 0;
}
