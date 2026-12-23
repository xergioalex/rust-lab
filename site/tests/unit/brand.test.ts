import { expect, test } from 'vitest';
import { brand } from '@/brand.ts';

test('the search description has a length that search engines show whole', () => {
  expect(brand.description.length).toBeGreaterThanOrEqual(130);
  expect(brand.description.length).toBeLessThanOrEqual(160);
});
