#[doc = "Register `DEMFIDC0` reader"]
pub type R = crate::R<Demfidc0Spec>;
#[doc = "Register `DEMFIDC0` writer"]
pub type W = crate::W<Demfidc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Accen> for bool {
    #[inline(always)]
    fn from(variant: Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type AccenR = crate::BitReader<Accen>;
impl AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accen {
        match self.bits {
            true => Accen::On,
            false => Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Accen::Off
    }
}
#[doc = "Field `ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type AccenW<'a, REG> = crate::BitWriter<'a, REG, Accen>;
impl<'a, REG> AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Accmode> for bool {
    #[inline(always)]
    fn from(variant: Accmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCMODE` reader - Internal. Only to be used through TI provided API."]
pub type AccmodeR = crate::BitReader<Accmode>;
impl AccmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accmode {
        match self.bits {
            true => Accmode::Cont,
            false => Accmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Accmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Accmode::Single
    }
}
#[doc = "Field `ACCMODE` writer - Internal. Only to be used through TI provided API."]
pub type AccmodeW<'a, REG> = crate::BitWriter<'a, REG, Accmode>;
impl<'a, REG> AccmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Smpl512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Smpl128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Smpl32 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Smpl8 = 0,
}
impl From<Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Accperiod {}
#[doc = "Field `ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type AccperiodR = crate::FieldReader<Accperiod>;
impl AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accperiod {
        match self.bits {
            3 => Accperiod::Smpl512,
            2 => Accperiod::Smpl128,
            1 => Accperiod::Smpl32,
            0 => Accperiod::Smpl8,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl512(&self) -> bool {
        *self == Accperiod::Smpl512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl128(&self) -> bool {
        *self == Accperiod::Smpl128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl32(&self) -> bool {
        *self == Accperiod::Smpl32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl8(&self) -> bool {
        *self == Accperiod::Smpl8
    }
}
#[doc = "Field `ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type AccperiodW<'a, REG> = crate::FieldWriter<'a, REG, 2, Accperiod, crate::Safe>;
impl<'a, REG> AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl512(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl128(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl32(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl8(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Compsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Acc = 2,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Manual = 0,
}
impl From<Compsel> for u8 {
    #[inline(always)]
    fn from(variant: Compsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compsel {
    type Ux = u8;
}
impl crate::IsEnum for Compsel {}
#[doc = "Field `COMPSEL` reader - Internal. Only to be used through TI provided API."]
pub type CompselR = crate::FieldReader<Compsel>;
impl CompselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compsel> {
        match self.bits {
            2 => Some(Compsel::Acc),
            0 => Some(Compsel::Manual),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Compsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Compsel::Manual
    }
}
#[doc = "Field `COMPSEL` writer - Internal. Only to be used through TI provided API."]
pub type CompselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Compsel>;
impl<'a, REG> CompselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Manual)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accen(&self) -> AccenR {
        AccenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accmode(&self) -> AccmodeR {
        AccmodeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accperiod(&self) -> AccperiodR {
        AccperiodR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compsel(&self) -> CompselR {
        CompselR::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accen(&mut self) -> AccenW<Demfidc0Spec> {
        AccenW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accmode(&mut self) -> AccmodeW<Demfidc0Spec> {
        AccmodeW::new(self, 1)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accperiod(&mut self) -> AccperiodW<Demfidc0Spec> {
        AccperiodW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compsel(&mut self) -> CompselW<Demfidc0Spec> {
        CompselW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfidc0Spec;
impl crate::RegisterSpec for Demfidc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfidc0::R`](R) reader structure"]
impl crate::Readable for Demfidc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demfidc0::W`](W) writer structure"]
impl crate::Writable for Demfidc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFIDC0 to value 0"]
impl crate::Resettable for Demfidc0Spec {
    const RESET_VALUE: u32 = 0;
}
