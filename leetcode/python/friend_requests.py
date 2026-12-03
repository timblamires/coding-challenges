class Solution:
    def friendRequests(
        self, n: int, restrictions: list[list[int]], requests: list[list[int]]
    ) -> list[bool]:
        reqs = len(requests)
        request_log = [False for _ in range(reqs)]
        graph = [i for i in range(n)]
        restriction_matrix = [[False for _ in range(n)] for _ in range(n)]
        for l, r in restrictions:
            restriction_matrix[l][r] = True
            restriction_matrix[r][l] = True

        for i, (l, r) in enumerate(requests):
            l_leader = uf_leader(graph, l)
            r_leader = uf_leader(graph, r)
            if restriction_matrix[l][r]:
                continue
            request_log[i] = True
            uf_union_leaders(graph, l_leader, r_leader)
            for i in range(n):
                restriction_matrix[r_leader][i] |= restriction_matrix[l_leader][i]

        return request_log


def uf_leader(graph: list[int], n: int) -> int:
    if graph[n] == n:
        return n
    leader = uf_leader(graph, graph[n])
    graph[n] = leader
    return leader


def uf_union_leaders(graph: list[int], l: int, r: int):
    graph[l] = r
