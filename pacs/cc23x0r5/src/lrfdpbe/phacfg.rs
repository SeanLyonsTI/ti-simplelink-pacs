#[doc = "Register `PHACFG` reader"]
pub type R = crate::R<PhacfgSpec>;
#[doc = "Register `PHACFG` writer"]
pub type W = crate::W<PhacfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    White = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Crc = 0,
}
impl From<Mode0> for bool {
    #[inline(always)]
    fn from(variant: Mode0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODE0` reader - Internal. Only to be used through TI provided API."]
pub type Mode0R = crate::BitReader<Mode0>;
impl Mode0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode0 {
        match self.bits {
            true => Mode0::White,
            false => Mode0::Crc,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_white(&self) -> bool {
        *self == Mode0::White
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_crc(&self) -> bool {
        *self == Mode0::Crc
    }
}
#[doc = "Field `MODE0` writer - Internal. Only to be used through TI provided API."]
pub type Mode0W<'a, REG> = crate::BitWriter<'a, REG, Mode0>;
impl<'a, REG> Mode0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn white(self) -> &'a mut crate::W<REG> {
        self.variant(Mode0::White)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crc(self) -> &'a mut crate::W<REG> {
        self.variant(Mode0::Crc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode1 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Paral = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Casc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Indep = 0,
}
impl From<Mode1> for u8 {
    #[inline(always)]
    fn from(variant: Mode1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mode1 {
    type Ux = u8;
}
impl crate::IsEnum for Mode1 {}
#[doc = "Field `MODE1` reader - Internal. Only to be used through TI provided API."]
pub type Mode1R = crate::FieldReader<Mode1>;
impl Mode1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mode1> {
        match self.bits {
            2 => Some(Mode1::Paral),
            1 => Some(Mode1::Casc),
            0 => Some(Mode1::Indep),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_paral(&self) -> bool {
        *self == Mode1::Paral
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_casc(&self) -> bool {
        *self == Mode1::Casc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_indep(&self) -> bool {
        *self == Mode1::Indep
    }
}
#[doc = "Field `MODE1` writer - Internal. Only to be used through TI provided API."]
pub type Mode1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Mode1>;
impl<'a, REG> Mode1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn paral(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Paral)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn casc(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Casc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn indep(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Indep)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode0(&self) -> Mode0R {
        Mode0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode1(&self) -> Mode1R {
        Mode1R::new(((self.bits >> 1) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode0(&mut self) -> Mode0W<PhacfgSpec> {
        Mode0W::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode1(&mut self) -> Mode1W<PhacfgSpec> {
        Mode1W::new(self, 1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phacfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phacfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhacfgSpec;
impl crate::RegisterSpec for PhacfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phacfg::R`](R) reader structure"]
impl crate::Readable for PhacfgSpec {}
#[doc = "`write(|w| ..)` method takes [`phacfg::W`](W) writer structure"]
impl crate::Writable for PhacfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PHACFG to value 0"]
impl crate::Resettable for PhacfgSpec {
    const RESET_VALUE: u32 = 0;
}
