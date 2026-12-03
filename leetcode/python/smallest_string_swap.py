class Solution:
    def smallestStringWithSwaps(self, s: str, pairs: list[list[int]]) -> str:
        n = len(s)
        graph = [{i} for i in range(n)]
        smallest_string = ["" for _ in range(n)]
        for l, r in pairs:
            graph[l].add(r)
            graph[r].add(l)

        stack = []
        for i in range(n):
            if smallest_string[i]:
                continue
            cur_connections: set[int] = set()
            stack = [i]
            while stack:
                cur = stack.pop()
                if cur in cur_connections:
                    continue
                cur_connections.add(cur)
                stack.extend(graph[cur])

            for j, char in zip(
                sorted(cur_connections), sorted(s[j] for j in cur_connections)
            ):
                smallest_string[j] = char

        return "".join(smallest_string)
