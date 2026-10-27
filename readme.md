Team: Badirou Waaris, Huang Derek, Morrobel Brayhan
---
# Summary and Motivation.
The project we will be working on is Fizzle. Network applications process inputs via threads. Due to multi-threading, running the same input could result in different outcomes.  A network application receives inputs, and it could possibly encounter inputs that result in undesirable behavior. Some inputs could be malicious, they could compromise or crash the system. Or, the input could just be invalid, such as a file that is too large or in an unsupported format. Encountering such malicious input could result in an error. Because of multi-threading, it is possible that if there is an error, that the error is only triggered when threads are executed in a specific way. And the fact that the error only occurs when threads are executed in a specific way, is a vulnerability of the network application. If we run the input again, we are not guaranteed to receive the same error, the output will not be consistent and therefore we cannot simply rely on re-running the input to replicate the error. Many solutions fail at resolving this issue because they fail to deal with the asynchronous nature of these applications and the inputs they are receiving. Fizzle is a framework for testing network applications for these vulnerabilities. Fizzle achieves an effective and reproducible workflow by interposing system calls, sequential execution of multi-threatening, simulating multi-modal network connections, and controlling system randomization in a manner that is transparent to the application. Fizzle also identifies when an application has finished processing an input by tracking input/output primitives. 
	To replicate Fizzle, we will focus on it;s core functionalities and investigate how deterministic execution can improve network fuzzing. We will focus on recreating system calls, sequential multi-threatening, being able to simulate multi-modal network connections, and control system randomization. We will also look into how to implement input processing completion by tracking input/output operations. Once we are able to properly establish these components, we will evaluate our accomplished framework’s ability to execute tests and improve effectiveness. Wherever possible we will compare our results with the findings reported in the original paper, using metrics such as execution stability, code coverage, and test executions per second. We want to get as close as possible to the results of the original paper, because Fizzle is an important tool. Fizzle resolves a critical issue in network applications. Network applications do not always perform the same even with the inputs. The issue that comes with that is we are not able to replicate results when needed. Consider a multithreaded network server. 1, thread A receives a network message, 2, thread B processes a related event, 3, thread C handles a timeout or another connection. The order in which these threads execute can vary between runs. Network timing and random values can introduce additional variation. Suppose a fuzzer sends a message that causes a crash once. When you rerun the same test, the crash might not happen because the threads executed in a different order.


	
# Approach and Expected Outcome

We will have 3 phases: Understand, reproduce, test and readjust. To properly implement Fizzles functionalities, we will first dive deeper into the framework, to have a better understanding of how it works. We will identify the system requirements, dependencies, and implementation techniques used by the authors. Particular attention will be given to how FIZZLE intercepts system library calls, controls thread execution, simulates network connections, and controls system randomization. We will also investigate how it tracks synchronization and input/output (I/O) operations to determine when an application has finished processing an input. Understanding these mechanisms will help us establish a clear implementation plan and identify which components can be reproduced within the scope of our project. 
	Once we understand better how Fizzle works, we will have a linux environment for developing and for testing. The original research paper will serve as our main source [1]. Along with the code included in the paper. There is also a github repository that has source code, we will investigate that repository more, and where appropriate, use the code there as well. Finally, we will test the recreated framework, repeatedly experimenting with different kinds of inputs. We will use both valid and invalid inputs, to test the reliability of our framework. By the end of this project, we expect to have a framework that can perform deterministic fuzzing by sequential multi-threatening, being able to simulate multi-modal network connections, and control system randomization. 

### Division of Labor and Timeline
Group: Badirou Waaris, Huang Derek, Morrobel Brayhan

We need to divide amongst ourselves phase 2 and phase 3




---

### Phase 2: Developing
2.1) Sequential Execution of multi-threading 
The purpose of Sequential execution of multi-threads is to control which threads run next, to replicate outcomes. 
Brayhan will be in charge of this section

2.2) Simulate multi-modal network connections
	Badirou will be in charge of this section
2.3) Control system randomization
	Derek will be in charge of this section

Each member is responsible for managing system calls for their respective section. 

2.4) Tracking Input and Output processing completion
	Brayhan and Derek




### Phase 3: Testing and Adjusting
Badirou will be in charge of testing different inputs, and reporting his findings. Then, Derek and I will make sure to re-adjust wherever needed. Badirou will adjust the portion he worked on. 

---

References: 

[1] Bennett, Nathaniel, et al. “Fizzle: A Framework for Deterministic and Reproducible Network  
Fuzzing.” 2026 IEEE Symposium on Security and Privacy (SP), 2026, pp. 2868–2884. https://doi.org/10.1109/SP63933.2026.00091.


