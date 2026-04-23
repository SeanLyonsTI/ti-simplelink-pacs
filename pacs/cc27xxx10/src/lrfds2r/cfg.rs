#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ctl> for bool {
    #[inline(always)]
    fn from(variant: Ctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTL` reader - Internal. Only to be used through TI provided API."]
pub type CtlR = crate::BitReader<Ctl>;
impl CtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctl {
        match self.bits {
            true => Ctl::En,
            false => Ctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctl::Dis
    }
}
#[doc = "Field `CTL` writer - Internal. Only to be used through TI provided API."]
pub type CtlW<'a, REG> = crate::BitWriter<'a, REG, Ctl>;
impl<'a, REG> CtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Decstage = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Frontend = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Adcdig = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Synth = 0,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Internal. Only to be used through TI provided API."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            3 => Sel::Decstage,
            2 => Sel::Frontend,
            1 => Sel::Adcdig,
            0 => Sel::Synth,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_decstage(&self) -> bool {
        *self == Sel::Decstage
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_frontend(&self) -> bool {
        *self == Sel::Frontend
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_adcdig(&self) -> bool {
        *self == Sel::Adcdig
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_synth(&self) -> bool {
        *self == Sel::Synth
    }
}
#[doc = "Field `SEL` writer - Internal. Only to be used through TI provided API."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel, crate::Safe>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn decstage(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Decstage)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frontend(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Frontend)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdig(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Adcdig)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn synth(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Synth)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trigmode {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Onevent = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Periodic = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Oneshot = 0,
}
impl From<Trigmode> for u8 {
    #[inline(always)]
    fn from(variant: Trigmode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trigmode {
    type Ux = u8;
}
impl crate::IsEnum for Trigmode {}
#[doc = "Field `TRIGMODE` reader - Internal. Only to be used through TI provided API."]
pub type TrigmodeR = crate::FieldReader<Trigmode>;
impl TrigmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trigmode> {
        match self.bits {
            2 => Some(Trigmode::Onevent),
            1 => Some(Trigmode::Periodic),
            0 => Some(Trigmode::Oneshot),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_onevent(&self) -> bool {
        *self == Trigmode::Onevent
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_periodic(&self) -> bool {
        *self == Trigmode::Periodic
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_oneshot(&self) -> bool {
        *self == Trigmode::Oneshot
    }
}
#[doc = "Field `TRIGMODE` writer - Internal. Only to be used through TI provided API."]
pub type TrigmodeW<'a, REG> = crate::FieldWriter<'a, REG, 2, Trigmode>;
impl<'a, REG> TrigmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn onevent(self) -> &'a mut crate::W<REG> {
        self.variant(Trigmode::Onevent)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn periodic(self) -> &'a mut crate::W<REG> {
        self.variant(Trigmode::Periodic)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn oneshot(self) -> &'a mut crate::W<REG> {
        self.variant(Trigmode::Oneshot)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Last0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Last0> for bool {
    #[inline(always)]
    fn from(variant: Last0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LAST0` reader - Internal. Only to be used through TI provided API."]
pub type Last0R = crate::BitReader<Last0>;
impl Last0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Last0 {
        match self.bits {
            true => Last0::En,
            false => Last0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Last0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Last0::Dis
    }
}
#[doc = "Field `LAST0` writer - Internal. Only to be used through TI provided API."]
pub type Last0W<'a, REG> = crate::BitWriter<'a, REG, Last0>;
impl<'a, REG> Last0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Last0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Last0::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ctl(&self) -> CtlR {
        CtlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trigmode(&self) -> TrigmodeR {
        TrigmodeR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn last0(&self) -> Last0R {
        Last0R::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<CfgSpec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<CfgSpec> {
        SelW::new(self, 1)
    }
    #[doc = "Bits 3:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trigmode(&mut self) -> TrigmodeW<CfgSpec> {
        TrigmodeW::new(self, 3)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn last0(&mut self) -> Last0W<CfgSpec> {
        Last0W::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CFG to value 0"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0;
}
