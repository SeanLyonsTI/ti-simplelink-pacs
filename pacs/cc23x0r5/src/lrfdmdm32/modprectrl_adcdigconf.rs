#[doc = "Register `MODPRECTRL_ADCDIGCONF` reader"]
pub type R = crate::R<ModprectrlAdcdigconfSpec>;
#[doc = "Register `MODPRECTRL_ADCDIGCONF` writer"]
pub type W = crate::W<ModprectrlAdcdigconfSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ibranchen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Ibranchen> for bool {
    #[inline(always)]
    fn from(variant: Ibranchen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IBRANCHEN` reader - Internal. Only to be used through TI provided API."]
pub type IbranchenR = crate::BitReader<Ibranchen>;
impl IbranchenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ibranchen {
        match self.bits {
            true => Ibranchen::On,
            false => Ibranchen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Ibranchen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ibranchen::Off
    }
}
#[doc = "Field `IBRANCHEN` writer - Internal. Only to be used through TI provided API."]
pub type IbranchenW<'a, REG> = crate::BitWriter<'a, REG, Ibranchen>;
impl<'a, REG> IbranchenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Ibranchen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ibranchen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qbranchen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Qbranchen> for bool {
    #[inline(always)]
    fn from(variant: Qbranchen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QBRANCHEN` reader - Internal. Only to be used through TI provided API."]
pub type QbranchenR = crate::BitReader<Qbranchen>;
impl QbranchenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qbranchen {
        match self.bits {
            true => Qbranchen::On,
            false => Qbranchen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Qbranchen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Qbranchen::Off
    }
}
#[doc = "Field `QBRANCHEN` writer - Internal. Only to be used through TI provided API."]
pub type QbranchenW<'a, REG> = crate::BitWriter<'a, REG, Qbranchen>;
impl<'a, REG> QbranchenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Qbranchen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Qbranchen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Size {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Bits16 = 15,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Bits8 = 7,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Bits4 = 3,
}
impl From<Size> for u8 {
    #[inline(always)]
    fn from(variant: Size) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Size {
    type Ux = u8;
}
impl crate::IsEnum for Size {}
#[doc = "Field `SIZE` reader - Internal. Only to be used through TI provided API."]
pub type SizeR = crate::FieldReader<Size>;
impl SizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Size> {
        match self.bits {
            15 => Some(Size::Bits16),
            7 => Some(Size::Bits8),
            3 => Some(Size::Bits4),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == Size::Bits16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == Size::Bits8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == Size::Bits4
    }
}
#[doc = "Field `SIZE` writer - Internal. Only to be used through TI provided API."]
pub type SizeW<'a, REG> = crate::FieldWriter<'a, REG, 4, Size>;
impl<'a, REG> SizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut crate::W<REG> {
        self.variant(Size::Bits16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut crate::W<REG> {
        self.variant(Size::Bits8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut crate::W<REG> {
        self.variant(Size::Bits4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reps {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Reps16 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Reps15 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Reps14 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Reps13 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Reps12 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Reps11 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Reps10 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Reps9 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Reps8 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Reps7 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Reps6 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Reps5 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Reps4 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Reps3 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reps2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Reps1 = 0,
}
impl From<Reps> for u8 {
    #[inline(always)]
    fn from(variant: Reps) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Reps {
    type Ux = u8;
}
impl crate::IsEnum for Reps {}
#[doc = "Field `REPS` reader - Internal. Only to be used through TI provided API."]
pub type RepsR = crate::FieldReader<Reps>;
impl RepsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Reps {
        match self.bits {
            15 => Reps::Reps16,
            14 => Reps::Reps15,
            13 => Reps::Reps14,
            12 => Reps::Reps13,
            11 => Reps::Reps12,
            10 => Reps::Reps11,
            9 => Reps::Reps10,
            8 => Reps::Reps9,
            7 => Reps::Reps8,
            6 => Reps::Reps7,
            5 => Reps::Reps6,
            4 => Reps::Reps5,
            3 => Reps::Reps4,
            2 => Reps::Reps3,
            1 => Reps::Reps2,
            0 => Reps::Reps1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps16(&self) -> bool {
        *self == Reps::Reps16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps15(&self) -> bool {
        *self == Reps::Reps15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps14(&self) -> bool {
        *self == Reps::Reps14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps13(&self) -> bool {
        *self == Reps::Reps13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps12(&self) -> bool {
        *self == Reps::Reps12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps11(&self) -> bool {
        *self == Reps::Reps11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps10(&self) -> bool {
        *self == Reps::Reps10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps9(&self) -> bool {
        *self == Reps::Reps9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps8(&self) -> bool {
        *self == Reps::Reps8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps7(&self) -> bool {
        *self == Reps::Reps7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps6(&self) -> bool {
        *self == Reps::Reps6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps5(&self) -> bool {
        *self == Reps::Reps5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps4(&self) -> bool {
        *self == Reps::Reps4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps3(&self) -> bool {
        *self == Reps::Reps3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps2(&self) -> bool {
        *self == Reps::Reps2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reps1(&self) -> bool {
        *self == Reps::Reps1
    }
}
#[doc = "Field `REPS` writer - Internal. Only to be used through TI provided API."]
pub type RepsW<'a, REG> = crate::FieldWriter<'a, REG, 4, Reps, crate::Safe>;
impl<'a, REG> RepsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps16(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps15(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps14(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps13(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps12(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps11(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps10(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps9(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps8(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps7(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps6(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps5(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps4(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps3(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps2(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps1(self) -> &'a mut crate::W<REG> {
        self.variant(Reps::Reps1)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ibranchen(&self) -> IbranchenR {
        IbranchenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qbranchen(&self) -> QbranchenR {
        QbranchenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn size(&self) -> SizeR {
        SizeR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reps(&self) -> RepsR {
        RepsR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ibranchen(&mut self) -> IbranchenW<ModprectrlAdcdigconfSpec> {
        IbranchenW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qbranchen(&mut self) -> QbranchenW<ModprectrlAdcdigconfSpec> {
        QbranchenW::new(self, 1)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn size(&mut self) -> SizeW<ModprectrlAdcdigconfSpec> {
        SizeW::new(self, 16)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn reps(&mut self) -> RepsW<ModprectrlAdcdigconfSpec> {
        RepsW::new(self, 20)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modprectrl_adcdigconf::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modprectrl_adcdigconf::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModprectrlAdcdigconfSpec;
impl crate::RegisterSpec for ModprectrlAdcdigconfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modprectrl_adcdigconf::R`](R) reader structure"]
impl crate::Readable for ModprectrlAdcdigconfSpec {}
#[doc = "`write(|w| ..)` method takes [`modprectrl_adcdigconf::W`](W) writer structure"]
impl crate::Writable for ModprectrlAdcdigconfSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODPRECTRL_ADCDIGCONF to value 0"]
impl crate::Resettable for ModprectrlAdcdigconfSpec {
    const RESET_VALUE: u32 = 0;
}
