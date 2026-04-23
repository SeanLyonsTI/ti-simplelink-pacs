#[doc = "Register `GPOE` reader"]
pub type R = crate::R<GpoeSpec>;
#[doc = "Register `GPOE` writer"]
pub type W = crate::W<GpoeSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe0> for bool {
    #[inline(always)]
    fn from(variant: Gpoe0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE0` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe0R = crate::BitReader<Gpoe0>;
impl Gpoe0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe0 {
        match self.bits {
            true => Gpoe0::One,
            false => Gpoe0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe0::Zero
    }
}
#[doc = "Field `GPOE0` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe0W<'a, REG> = crate::BitWriter<'a, REG, Gpoe0>;
impl<'a, REG> Gpoe0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe1> for bool {
    #[inline(always)]
    fn from(variant: Gpoe1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE1` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe1R = crate::BitReader<Gpoe1>;
impl Gpoe1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe1 {
        match self.bits {
            true => Gpoe1::One,
            false => Gpoe1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe1::Zero
    }
}
#[doc = "Field `GPOE1` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe1W<'a, REG> = crate::BitWriter<'a, REG, Gpoe1>;
impl<'a, REG> Gpoe1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe2> for bool {
    #[inline(always)]
    fn from(variant: Gpoe2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE2` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe2R = crate::BitReader<Gpoe2>;
impl Gpoe2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe2 {
        match self.bits {
            true => Gpoe2::One,
            false => Gpoe2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe2::Zero
    }
}
#[doc = "Field `GPOE2` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe2W<'a, REG> = crate::BitWriter<'a, REG, Gpoe2>;
impl<'a, REG> Gpoe2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe3> for bool {
    #[inline(always)]
    fn from(variant: Gpoe3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE3` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe3R = crate::BitReader<Gpoe3>;
impl Gpoe3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe3 {
        match self.bits {
            true => Gpoe3::One,
            false => Gpoe3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe3::Zero
    }
}
#[doc = "Field `GPOE3` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe3W<'a, REG> = crate::BitWriter<'a, REG, Gpoe3>;
impl<'a, REG> Gpoe3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe4> for bool {
    #[inline(always)]
    fn from(variant: Gpoe4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE4` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe4R = crate::BitReader<Gpoe4>;
impl Gpoe4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe4 {
        match self.bits {
            true => Gpoe4::One,
            false => Gpoe4::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe4::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe4::Zero
    }
}
#[doc = "Field `GPOE4` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe4W<'a, REG> = crate::BitWriter<'a, REG, Gpoe4>;
impl<'a, REG> Gpoe4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe4::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe4::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe5> for bool {
    #[inline(always)]
    fn from(variant: Gpoe5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE5` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe5R = crate::BitReader<Gpoe5>;
impl Gpoe5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe5 {
        match self.bits {
            true => Gpoe5::One,
            false => Gpoe5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe5::Zero
    }
}
#[doc = "Field `GPOE5` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe5W<'a, REG> = crate::BitWriter<'a, REG, Gpoe5>;
impl<'a, REG> Gpoe5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe5::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe5::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe6> for bool {
    #[inline(always)]
    fn from(variant: Gpoe6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE6` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe6R = crate::BitReader<Gpoe6>;
impl Gpoe6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe6 {
        match self.bits {
            true => Gpoe6::One,
            false => Gpoe6::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe6::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe6::Zero
    }
}
#[doc = "Field `GPOE6` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe6W<'a, REG> = crate::BitWriter<'a, REG, Gpoe6>;
impl<'a, REG> Gpoe6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe6::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe6::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpoe7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpoe7> for bool {
    #[inline(always)]
    fn from(variant: Gpoe7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPOE7` reader - Internal. Only to be used through TI provided API."]
pub type Gpoe7R = crate::BitReader<Gpoe7>;
impl Gpoe7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpoe7 {
        match self.bits {
            true => Gpoe7::One,
            false => Gpoe7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpoe7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpoe7::Zero
    }
}
#[doc = "Field `GPOE7` writer - Internal. Only to be used through TI provided API."]
pub type Gpoe7W<'a, REG> = crate::BitWriter<'a, REG, Gpoe7>;
impl<'a, REG> Gpoe7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpoe7::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe0(&self) -> Gpoe0R {
        Gpoe0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe1(&self) -> Gpoe1R {
        Gpoe1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe2(&self) -> Gpoe2R {
        Gpoe2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe3(&self) -> Gpoe3R {
        Gpoe3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe4(&self) -> Gpoe4R {
        Gpoe4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe5(&self) -> Gpoe5R {
        Gpoe5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe6(&self) -> Gpoe6R {
        Gpoe6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpoe7(&self) -> Gpoe7R {
        Gpoe7R::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe0(&mut self) -> Gpoe0W<GpoeSpec> {
        Gpoe0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe1(&mut self) -> Gpoe1W<GpoeSpec> {
        Gpoe1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe2(&mut self) -> Gpoe2W<GpoeSpec> {
        Gpoe2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe3(&mut self) -> Gpoe3W<GpoeSpec> {
        Gpoe3W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe4(&mut self) -> Gpoe4W<GpoeSpec> {
        Gpoe4W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe5(&mut self) -> Gpoe5W<GpoeSpec> {
        Gpoe5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe6(&mut self) -> Gpoe6W<GpoeSpec> {
        Gpoe6W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpoe7(&mut self) -> Gpoe7W<GpoeSpec> {
        Gpoe7W::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoe::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoe::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpoeSpec;
impl crate::RegisterSpec for GpoeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpoe::R`](R) reader structure"]
impl crate::Readable for GpoeSpec {}
#[doc = "`write(|w| ..)` method takes [`gpoe::W`](W) writer structure"]
impl crate::Writable for GpoeSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GPOE to value 0"]
impl crate::Resettable for GpoeSpec {
    const RESET_VALUE: u32 = 0;
}
