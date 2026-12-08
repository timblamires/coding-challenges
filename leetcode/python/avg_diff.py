class Solution:
    def minimumAverageDifference(self, nums: list[int]) -> int:
        left_sum = 0
        right_sum = sum(nums)
        n = len(nums)
        min_diff = 0
        min_diff_i = -1
        for i in range(n):
            left_sum += nums[i]
            left_avg = left_sum // (i + 1)
            right_sum -= nums[i]
            right_avg = (right_sum // (n - i - 1)) if (n - i - 1) else 0
            cur_diff = abs(left_avg - right_avg)
            if min_diff_i == -1 or (min_diff > cur_diff):
                min_diff_i = i
                min_diff = cur_diff
        return min_diff_i
