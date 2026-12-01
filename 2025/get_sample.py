import sys
from html.parser import HTMLParser

class BiggestPreFinder(HTMLParser):
    def __init__(self):
        super().__init__()
        self.in_pre = False
        self.biggest_pre = ''
        self.current_pre = ''

    def handle_starttag(self, tag, attrs):
        if tag == 'pre':
            self.in_pre = True

    def handle_endtag(self, tag):
        if tag == 'pre':
            self.in_pre = False
            if len(self.current_pre) > len(self.biggest_pre):
                self.biggest_pre = self.current_pre
            self.current_pre = ''

    def handle_data(self, data):
        if self.in_pre:
            self.current_pre += data

def main():
    parser = BiggestPreFinder()
    parser.feed(sys.stdin.read())
    print(parser.biggest_pre, end='')

main()