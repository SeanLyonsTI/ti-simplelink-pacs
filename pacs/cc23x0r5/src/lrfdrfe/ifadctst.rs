#[doc = "Register `IFADCTST` reader"]
pub type R = crate::R<IfadctstSpec>;
#[doc = "Register `IFADCTST` writer"]
pub type W = crate::W<IfadctstSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Extclkn1 = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    None = 0,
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
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            31 => Some(Sel::Extclkn1),
            0 => Some(Sel::None),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_extclkn1(&self) -> bool {
        *self == Sel::Extclkn1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - Internal. Only to be used through TI provided API."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 5, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extclkn1(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Extclkn1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qcaldbc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Comp1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Comp0 = 0,
}
impl From<Qcaldbc> for bool {
    #[inline(always)]
    fn from(variant: Qcaldbc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QCALDBC` reader - Internal. Only to be used through TI provided API."]
pub type QcaldbcR = crate::BitReader<Qcaldbc>;
impl QcaldbcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qcaldbc {
        match self.bits {
            true => Qcaldbc::Comp1,
            false => Qcaldbc::Comp0,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == Qcaldbc::Comp1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp0(&self) -> bool {
        *self == Qcaldbc::Comp0
    }
}
#[doc = "Field `QCALDBC` writer - Internal. Only to be used through TI provided API."]
pub type QcaldbcW<'a, REG> = crate::BitWriter<'a, REG, Qcaldbc>;
impl<'a, REG> QcaldbcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbc::Comp1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp0(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbc::Comp0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qcaldbiq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Comp1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Comp0 = 0,
}
impl From<Qcaldbiq> for bool {
    #[inline(always)]
    fn from(variant: Qcaldbiq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QCALDBIQ` reader - Internal. Only to be used through TI provided API."]
pub type QcaldbiqR = crate::BitReader<Qcaldbiq>;
impl QcaldbiqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qcaldbiq {
        match self.bits {
            true => Qcaldbiq::Comp1,
            false => Qcaldbiq::Comp0,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == Qcaldbiq::Comp1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp0(&self) -> bool {
        *self == Qcaldbiq::Comp0
    }
}
#[doc = "Field `QCALDBIQ` writer - Internal. Only to be used through TI provided API."]
pub type QcaldbiqW<'a, REG> = crate::BitWriter<'a, REG, Qcaldbiq>;
impl<'a, REG> QcaldbiqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbiq::Comp1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp0(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbiq::Comp0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extcurr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Extcurr> for bool {
    #[inline(always)]
    fn from(variant: Extcurr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXTCURR` reader - Internal. Only to be used through TI provided API."]
pub type ExtcurrR = crate::BitReader<Extcurr>;
impl ExtcurrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Extcurr {
        match self.bits {
            true => Extcurr::En,
            false => Extcurr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Extcurr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Extcurr::Dis
    }
}
#[doc = "Field `EXTCURR` writer - Internal. Only to be used through TI provided API."]
pub type ExtcurrW<'a, REG> = crate::BitWriter<'a, REG, Extcurr>;
impl<'a, REG> ExtcurrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Extcurr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Extcurr::Dis)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qcaldbc(&self) -> QcaldbcR {
        QcaldbcR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qcaldbiq(&self) -> QcaldbiqR {
        QcaldbiqR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extcurr(&self) -> ExtcurrR {
        ExtcurrR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<IfadctstSpec> {
        SelW::new(self, 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qcaldbc(&mut self) -> QcaldbcW<IfadctstSpec> {
        QcaldbcW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qcaldbiq(&mut self) -> QcaldbiqW<IfadctstSpec> {
        QcaldbiqW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn extcurr(&mut self) -> ExtcurrW<IfadctstSpec> {
        ExtcurrW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadctst::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadctst::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadctstSpec;
impl crate::RegisterSpec for IfadctstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadctst::R`](R) reader structure"]
impl crate::Readable for IfadctstSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadctst::W`](W) writer structure"]
impl crate::Writable for IfadctstSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCTST to value 0"]
impl crate::Resettable for IfadctstSpec {
    const RESET_VALUE: u32 = 0;
}
