#[doc = "Register `MODSYMMAP1_MODSYMMAP0` reader"]
pub type R = crate::R<Modsymmap1Modsymmap0Spec>;
#[doc = "Register `MODSYMMAP1_MODSYMMAP0` writer"]
pub type W = crate::W<Modsymmap1Modsymmap0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym0 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym0> for u8 {
    #[inline(always)]
    fn from(variant: Sym0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym0 {
    type Ux = u8;
}
impl crate::IsEnum for Sym0 {}
#[doc = "Field `SYM0` reader - Internal. Only to be used through TI provided API."]
pub type Sym0R = crate::FieldReader<Sym0>;
impl Sym0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym0> {
        match self.bits {
            15 => Some(Sym0::Allones),
            0 => Some(Sym0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym0::Allzeros
    }
}
#[doc = "Field `SYM0` writer - Internal. Only to be used through TI provided API."]
pub type Sym0W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym0>;
impl<'a, REG> Sym0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym1 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym1> for u8 {
    #[inline(always)]
    fn from(variant: Sym1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym1 {
    type Ux = u8;
}
impl crate::IsEnum for Sym1 {}
#[doc = "Field `SYM1` reader - Internal. Only to be used through TI provided API."]
pub type Sym1R = crate::FieldReader<Sym1>;
impl Sym1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym1> {
        match self.bits {
            15 => Some(Sym1::Allones),
            0 => Some(Sym1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym1::Allzeros
    }
}
#[doc = "Field `SYM1` writer - Internal. Only to be used through TI provided API."]
pub type Sym1W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym1>;
impl<'a, REG> Sym1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym1::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym2 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym2> for u8 {
    #[inline(always)]
    fn from(variant: Sym2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym2 {
    type Ux = u8;
}
impl crate::IsEnum for Sym2 {}
#[doc = "Field `SYM2` reader - Internal. Only to be used through TI provided API."]
pub type Sym2R = crate::FieldReader<Sym2>;
impl Sym2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym2> {
        match self.bits {
            15 => Some(Sym2::Allones),
            0 => Some(Sym2::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym2::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym2::Allzeros
    }
}
#[doc = "Field `SYM2` writer - Internal. Only to be used through TI provided API."]
pub type Sym2W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym2>;
impl<'a, REG> Sym2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym2::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym2::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym3> for u8 {
    #[inline(always)]
    fn from(variant: Sym3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym3 {
    type Ux = u8;
}
impl crate::IsEnum for Sym3 {}
#[doc = "Field `SYM3` reader - Internal. Only to be used through TI provided API."]
pub type Sym3R = crate::FieldReader<Sym3>;
impl Sym3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym3> {
        match self.bits {
            15 => Some(Sym3::Allones),
            0 => Some(Sym3::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym3::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym3::Allzeros
    }
}
#[doc = "Field `SYM3` writer - Internal. Only to be used through TI provided API."]
pub type Sym3W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym3>;
impl<'a, REG> Sym3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym3::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym3::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym4 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym4> for u8 {
    #[inline(always)]
    fn from(variant: Sym4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym4 {
    type Ux = u8;
}
impl crate::IsEnum for Sym4 {}
#[doc = "Field `SYM4` reader - Internal. Only to be used through TI provided API."]
pub type Sym4R = crate::FieldReader<Sym4>;
impl Sym4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym4> {
        match self.bits {
            15 => Some(Sym4::Allones),
            0 => Some(Sym4::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym4::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym4::Allzeros
    }
}
#[doc = "Field `SYM4` writer - Internal. Only to be used through TI provided API."]
pub type Sym4W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym4>;
impl<'a, REG> Sym4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym4::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym4::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym5 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym5> for u8 {
    #[inline(always)]
    fn from(variant: Sym5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym5 {
    type Ux = u8;
}
impl crate::IsEnum for Sym5 {}
#[doc = "Field `SYM5` reader - Internal. Only to be used through TI provided API."]
pub type Sym5R = crate::FieldReader<Sym5>;
impl Sym5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym5> {
        match self.bits {
            15 => Some(Sym5::Allones),
            0 => Some(Sym5::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym5::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym5::Allzeros
    }
}
#[doc = "Field `SYM5` writer - Internal. Only to be used through TI provided API."]
pub type Sym5W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym5>;
impl<'a, REG> Sym5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym5::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym5::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym6 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym6> for u8 {
    #[inline(always)]
    fn from(variant: Sym6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym6 {
    type Ux = u8;
}
impl crate::IsEnum for Sym6 {}
#[doc = "Field `SYM6` reader - Internal. Only to be used through TI provided API."]
pub type Sym6R = crate::FieldReader<Sym6>;
impl Sym6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym6> {
        match self.bits {
            15 => Some(Sym6::Allones),
            0 => Some(Sym6::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym6::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym6::Allzeros
    }
}
#[doc = "Field `SYM6` writer - Internal. Only to be used through TI provided API."]
pub type Sym6W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym6>;
impl<'a, REG> Sym6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym6::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym6::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sym7 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sym7> for u8 {
    #[inline(always)]
    fn from(variant: Sym7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sym7 {
    type Ux = u8;
}
impl crate::IsEnum for Sym7 {}
#[doc = "Field `SYM7` reader - Internal. Only to be used through TI provided API."]
pub type Sym7R = crate::FieldReader<Sym7>;
impl Sym7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sym7> {
        match self.bits {
            15 => Some(Sym7::Allones),
            0 => Some(Sym7::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sym7::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sym7::Allzeros
    }
}
#[doc = "Field `SYM7` writer - Internal. Only to be used through TI provided API."]
pub type Sym7W<'a, REG> = crate::FieldWriter<'a, REG, 4, Sym7>;
impl<'a, REG> Sym7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sym7::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sym7::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym0(&self) -> Sym0R {
        Sym0R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym1(&self) -> Sym1R {
        Sym1R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym2(&self) -> Sym2R {
        Sym2R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym3(&self) -> Sym3R {
        Sym3R::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym4(&self) -> Sym4R {
        Sym4R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym5(&self) -> Sym5R {
        Sym5R::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym6(&self) -> Sym6R {
        Sym6R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym7(&self) -> Sym7R {
        Sym7R::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym0(&mut self) -> Sym0W<Modsymmap1Modsymmap0Spec> {
        Sym0W::new(self, 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym1(&mut self) -> Sym1W<Modsymmap1Modsymmap0Spec> {
        Sym1W::new(self, 4)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym2(&mut self) -> Sym2W<Modsymmap1Modsymmap0Spec> {
        Sym2W::new(self, 8)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym3(&mut self) -> Sym3W<Modsymmap1Modsymmap0Spec> {
        Sym3W::new(self, 12)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym4(&mut self) -> Sym4W<Modsymmap1Modsymmap0Spec> {
        Sym4W::new(self, 16)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym5(&mut self) -> Sym5W<Modsymmap1Modsymmap0Spec> {
        Sym5W::new(self, 20)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym6(&mut self) -> Sym6W<Modsymmap1Modsymmap0Spec> {
        Sym6W::new(self, 24)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sym7(&mut self) -> Sym7W<Modsymmap1Modsymmap0Spec> {
        Sym7W::new(self, 28)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsymmap1_modsymmap0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsymmap1_modsymmap0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Modsymmap1Modsymmap0Spec;
impl crate::RegisterSpec for Modsymmap1Modsymmap0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modsymmap1_modsymmap0::R`](R) reader structure"]
impl crate::Readable for Modsymmap1Modsymmap0Spec {}
#[doc = "`write(|w| ..)` method takes [`modsymmap1_modsymmap0::W`](W) writer structure"]
impl crate::Writable for Modsymmap1Modsymmap0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODSYMMAP1_MODSYMMAP0 to value 0"]
impl crate::Resettable for Modsymmap1Modsymmap0Spec {
    const RESET_VALUE: u32 = 0;
}
