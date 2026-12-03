from functools import cache, lru_cache
from typing import List


class Solution:
    def maxSelectedElements(self, nums: List[int]) -> int:
        nums.sort()

        @lru_cache(maxsize=2**16)
        def maxCount(cur: int, i: int) -> int:
            if i >= len(nums):
                return 0

            n = nums[i]
            if n == cur or n == (cur + 1):
                return 1 + maxCount(cur + 1, i + 1)
            return maxCount(cur, i + 1)

        return max(
            (
                max(maxCount(n, i + 1), maxCount(n + 1, i + 1)) + 1
                for i, n in enumerate(nums)
            )
        )
