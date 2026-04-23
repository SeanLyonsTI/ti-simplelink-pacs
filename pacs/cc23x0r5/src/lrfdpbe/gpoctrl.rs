#[doc = "Register `GPOCTRL` reader"]
pub type R = crate::R<GpoctrlSpec>;
#[doc = "Register `GPOCTRL` writer"]
pub type W = crate::W<GpoctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo0> for bool {
    #[inline(always)]
    fn from(variant: Gpo0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO0` reader - Internal. Only to be used through TI provided API."]
pub type Gpo0R = crate::BitReader<Gpo0>;
impl Gpo0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo0 {
        match self.bits {
            true => Gpo0::One,
            false => Gpo0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo0::Zero
    }
}
#[doc = "Field `GPO0` writer - Internal. Only to be used through TI provided API."]
pub type Gpo0W<'a, REG> = crate::BitWriter<'a, REG, Gpo0>;
impl<'a, REG> Gpo0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo1> for bool {
    #[inline(always)]
    fn from(variant: Gpo1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO1` reader - Internal. Only to be used through TI provided API."]
pub type Gpo1R = crate::BitReader<Gpo1>;
impl Gpo1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo1 {
        match self.bits {
            true => Gpo1::One,
            false => Gpo1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo1::Zero
    }
}
#[doc = "Field `GPO1` writer - Internal. Only to be used through TI provided API."]
pub type Gpo1W<'a, REG> = crate::BitWriter<'a, REG, Gpo1>;
impl<'a, REG> Gpo1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo2> for bool {
    #[inline(always)]
    fn from(variant: Gpo2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO2` reader - Internal. Only to be used through TI provided API."]
pub type Gpo2R = crate::BitReader<Gpo2>;
impl Gpo2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo2 {
        match self.bits {
            true => Gpo2::One,
            false => Gpo2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo2::Zero
    }
}
#[doc = "Field `GPO2` writer - Internal. Only to be used through TI provided API."]
pub type Gpo2W<'a, REG> = crate::BitWriter<'a, REG, Gpo2>;
impl<'a, REG> Gpo2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo3> for bool {
    #[inline(always)]
    fn from(variant: Gpo3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO3` reader - Internal. Only to be used through TI provided API."]
pub type Gpo3R = crate::BitReader<Gpo3>;
impl Gpo3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo3 {
        match self.bits {
            true => Gpo3::One,
            false => Gpo3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo3::Zero
    }
}
#[doc = "Field `GPO3` writer - Internal. Only to be used through TI provided API."]
pub type Gpo3W<'a, REG> = crate::BitWriter<'a, REG, Gpo3>;
impl<'a, REG> Gpo3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo4> for bool {
    #[inline(always)]
    fn from(variant: Gpo4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO4` reader - Internal. Only to be used through TI provided API."]
pub type Gpo4R = crate::BitReader<Gpo4>;
impl Gpo4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo4 {
        match self.bits {
            true => Gpo4::One,
            false => Gpo4::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo4::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo4::Zero
    }
}
#[doc = "Field `GPO4` writer - Internal. Only to be used through TI provided API."]
pub type Gpo4W<'a, REG> = crate::BitWriter<'a, REG, Gpo4>;
impl<'a, REG> Gpo4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo5> for bool {
    #[inline(always)]
    fn from(variant: Gpo5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO5` reader - Internal. Only to be used through TI provided API."]
pub type Gpo5R = crate::BitReader<Gpo5>;
impl Gpo5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo5 {
        match self.bits {
            true => Gpo5::One,
            false => Gpo5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo5::Zero
    }
}
#[doc = "Field `GPO5` writer - Internal. Only to be used through TI provided API."]
pub type Gpo5W<'a, REG> = crate::BitWriter<'a, REG, Gpo5>;
impl<'a, REG> Gpo5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo6> for bool {
    #[inline(always)]
    fn from(variant: Gpo6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO6` reader - Internal. Only to be used through TI provided API."]
pub type Gpo6R = crate::BitReader<Gpo6>;
impl Gpo6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo6 {
        match self.bits {
            true => Gpo6::One,
            false => Gpo6::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo6::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo6::Zero
    }
}
#[doc = "Field `GPO6` writer - Internal. Only to be used through TI provided API."]
pub type Gpo6W<'a, REG> = crate::BitWriter<'a, REG, Gpo6>;
impl<'a, REG> Gpo6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo7> for bool {
    #[inline(always)]
    fn from(variant: Gpo7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO7` reader - Internal. Only to be used through TI provided API."]
pub type Gpo7R = crate::BitReader<Gpo7>;
impl Gpo7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo7 {
        match self.bits {
            true => Gpo7::One,
            false => Gpo7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo7::Zero
    }
}
#[doc = "Field `GPO7` writer - Internal. Only to be used through TI provided API."]
pub type Gpo7W<'a, REG> = crate::BitWriter<'a, REG, Gpo7>;
impl<'a, REG> Gpo7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo0(&self) -> Gpo0R {
        Gpo0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo1(&self) -> Gpo1R {
        Gpo1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo2(&self) -> Gpo2R {
        Gpo2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo3(&self) -> Gpo3R {
        Gpo3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo4(&self) -> Gpo4R {
        Gpo4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo5(&self) -> Gpo5R {
        Gpo5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo6(&self) -> Gpo6R {
        Gpo6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo7(&self) -> Gpo7R {
        Gpo7R::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo0(&mut self) -> Gpo0W<GpoctrlSpec> {
        Gpo0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo1(&mut self) -> Gpo1W<GpoctrlSpec> {
        Gpo1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo2(&mut self) -> Gpo2W<GpoctrlSpec> {
        Gpo2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo3(&mut self) -> Gpo3W<GpoctrlSpec> {
        Gpo3W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo4(&mut self) -> Gpo4W<GpoctrlSpec> {
        Gpo4W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo5(&mut self) -> Gpo5W<GpoctrlSpec> {
        Gpo5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo6(&mut self) -> Gpo6W<GpoctrlSpec> {
        Gpo6W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo7(&mut self) -> Gpo7W<GpoctrlSpec> {
        Gpo7W::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpoctrlSpec;
impl crate::RegisterSpec for GpoctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpoctrl::R`](R) reader structure"]
impl crate::Readable for GpoctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`gpoctrl::W`](W) writer structure"]
impl crate::Writable for GpoctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GPOCTRL to value 0"]
impl crate::Resettable for GpoctrlSpec {
    const RESET_VALUE: u32 = 0;
}
