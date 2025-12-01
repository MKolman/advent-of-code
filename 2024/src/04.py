def cnt(board):
    return sum(l.count('XMAS') + l.count('SAMX') for l in board)
def transpose(board):
    return list(map(''.join, zip(*board)))
def diagonals(board):
    for i in range(len(board)):
        yield ''.join(board[row][row-i] for row in range(i, min(len(board), len(board[0])+i)))
        yield ''.join(board[row][i-row] for row in range(max(0, i-len(board[0])), i+1))
    for i in range(1, len(board[0])):
        yield ''.join(board[col-i][col] for col in range(i, min(len(board)+i, len(board[0]))))
        yield ''.join(board[len(board)-1+i-col][col] for col in range(i, min(len(board[0]), len(board)+i)))
def part2(board):
    result = 0
    for i in range(1, len(board)-1):
        for j in range(1, len(board[i])-1):
            if board[i][j] != 'A':
                continue
            one = sorted([board[i+1][j+1], board[i-1][j-1]]) == ['M', 'S']
            two = sorted([board[i+1][j-1], board[i-1][j+1]]) == ['M', 'S']
            result += one and two
    return result

board = [l.strip() for l in open(0)]
print(cnt(board)+cnt(transpose(board))+cnt(diagonals(board)))
print(part2(board))