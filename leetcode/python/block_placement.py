from sortedcontainers import SortedDict
from typing import List, Generator
MAX_SZ = 10**5




class Solution:
    def getResults(self, queries: List[List[int]]) -> List[bool]:
        gaps = SortedDict()
        gaps[0] = MAX_SZ
        out =  []
        for q in queries:
            if q[0] == 1:
                pass
            else:
                assert  q[0] == 2







        return out
        # len(gaps)
        # print(gaps)
        #
        # gaps =list(gen_gaps(sorted([q[1] for q in queries if q[0] == 1])))
        # questions = [(q[1],q[2])  for q in queries if q[0] == 2]
        # breakpoint()
        # ans = {}
        # gap_i = 0
        # max_gap_so_far = 0
        # for q in sorted(questions):
        #     max_dist, size = q
        #     while gap_i < len(gaps) and gaps[gap_i][1] <= max_dist:
        #         start, end = gaps[gap_i]
        #         max_gap_so_far = max(max_gap_so_far, end - start)
        #         gap_i += 1
        #
        #     if gap_i < len(gaps) and gaps[gap_i][0] <= max_dist:
        #         max_gap_so_far = max(max_gap_so_far, max_dist - gaps[gap_i][0])
        #
        #     ans[q]  =size <= max_gap_so_far
        #
        # return [ans[q] for q in questions]

sol = Solution()
print(sol.getResults([[1,7],[2,7,6],[1,2],[2,7,5],[2,7,6]]))

