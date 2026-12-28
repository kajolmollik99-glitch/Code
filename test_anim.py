import time
import sys

def main():
    print("\033[2J\033[H", end="")
    for i in range(10):
        print(f"\033[H\033[1;36mTesting Terminal Animation Frame {i+1}/10\033[0m")
        print("  █  " * 10)
        print(" █ █ " * 10)
        time.sleep(0.5)
    print("\n\nAnimation Test Complete.")

if __name__ == '__main__':
    main()
